use anyhow::{anyhow, Result};
use chrono::{Timelike, Utc};
use dotenv::dotenv;
use reqwest;
use ssh2::Session;
use std::io::Read;
use std::net::TcpStream;
use std::time::Duration;

const GITHUB_RAW_BASE: &str = "https://raw.githubusercontent.com";

// ---------------------------------------------------------------------------
//  Helpers
// ---------------------------------------------------------------------------

fn load_env() -> (String, String, String, String, String) {
    dotenv().ok();
    let executor_ip = std::env::var("EXECUTOR_IP").expect("EXECUTOR_IP missing");
    let root_password = std::env::var("EXECUTOR_ROOT_PASSWORD")
        .expect("EXECUTOR_ROOT_PASSWORD missing");
    let github_user = std::env::var("GITHUB_USERNAME").expect("GITHUB_USERNAME missing");
    let github_repo = std::env::var("GITHUB_REPO").expect("GITHUB_REPO missing");
    let start_script = std::env::var("EXECUTOR_START_SCRIPT")
        .expect("EXECUTOR_START_SCRIPT missing");
    (executor_ip, root_password, github_user, github_repo, start_script)
}

// ---------------------------------------------------------------------------
//  SSH helpers
// ---------------------------------------------------------------------------

fn ssh_execute(ip: &str, password: &str, command: &str) -> Result<String> {
    let tcp = TcpStream::connect(format!("{}:22", ip))?;
    let mut session = Session::new()?;
    session.set_tcp_stream(tcp);
    session.handshake()?;
    session.userauth_password("root", password)?;
    let mut channel = session.channel_session()?;
    channel.exec(command)?;
    let mut output = String::new();
    channel.read_to_string(&mut output)?;
    channel.wait_close()?;
    Ok(output)
}

fn start_bot(ip: &str, password: &str, start_cmd: &str, shadow_mode: bool) -> Result<()> {
    if shadow_mode {
        println!(
            "[PHOENIX SHADOW] Would have executed: {} on {}",
            start_cmd, ip
        );
    } else {
        let output = ssh_execute(ip, password, start_cmd)?;
        println!("[Phoenix] Started bot on executor {}. Output: {}", ip, output);
    }
    Ok(())
}

fn kill_bot(ip: &str, password: &str, shadow_mode: bool) -> Result<()> {
    let kill_cmd = "pkill -f zero_risk_arb-cli || true; pkill -f sniper_bot || true; pkill -f start_bot.sh || true";
    if shadow_mode {
        println!(
            "[PHOENIX SHADOW] Would have executed kill command on {}: {}",
            ip, kill_cmd
        );
    } else {
        let output = ssh_execute(ip, password, kill_cmd)?;
        println!("[Phoenix] Kill signal output: {}", output);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
//  Persistence (state sync to GitHub)
// ---------------------------------------------------------------------------

async fn persistence_task(
    ip: &str,
    password: &str,
    github_user: &str,
    github_repo: &str,
    shadow_mode: bool,
) -> Result<()> {
    let pat = std::env::var("GITHUB_PAT").expect("GITHUB_PAT missing");
    let cmds = format!(
        "cd /root && git add manifest.log manifest.json && git commit -m 'Daily session sync' && git push https://{}:{}@github.com/{}/{}.git main",
        github_user, pat, github_user, github_repo
    );
    if shadow_mode {
        println!(
            "[PHOENIX SHADOW] Would have run persistence command: {} on {}",
            cmds, ip
        );
    } else {
        let output = ssh_execute(ip, password, &cmds)?;
        println!("[Phoenix] Persistence output: {}", output);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
//  ABORT_STRIKE gate (Intel-Node listener)
// ---------------------------------------------------------------------------

async fn check_abort_signal(github_user: &str, github_repo: &str) -> Result<bool> {
    let url = format!(
        "{}/{}/{}/main/ABORT_STRIKE",
        GITHUB_RAW_BASE, github_user, github_repo
    );
    let resp = reqwest::get(&url).await?;
    if resp.status().is_success() {
        let body = resp.text().await?;
        if body.trim().to_uppercase() == "ABORT" {
            return Ok(true);
        }
    }
    Ok(false)
}

fn send_kill_signal(ip: &str, password: &str, shadow_mode: bool) -> Result<()> {
    kill_bot(ip, password, shadow_mode)
}

// ---------------------------------------------------------------------------
//  Main loop — 24/7 lifecycle manager on Server 1
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<()> {
    let (executor_ip, password, github_user, github_repo, start_script) = load_env();
    let shadow_mode = std::env::var("SHADOW_MODE")
        .expect("SHADOW_MODE must be set") == "true";

    let mut spawned = false;
    let mut persistent_done = false;

    loop {
        let now = Utc::now();
        let hour = now.hour();
        let minute = now.minute();

        // ----- spawn at 13:00 UTC -----
        if hour == 13 && !spawned {
            println!("[Phoenix] Launching executor via SSH...");
            match start_bot(&executor_ip, &password, &start_script, shadow_mode) {
                Ok(_) => {
                    println!("[Phoenix] Executor launched on {}", executor_ip);
                    spawned = true;
                }
                Err(e) => eprintln!("[Phoenix] Failed to launch executor: {}", e),
            }
        }

        // ----- persistence at 19:58 UTC -----
        if hour == 19 && minute == 58 && !persistent_done {
            println!("[Phoenix] Executing persistence...");
            if let Err(e) =
                persistence_task(
                    &executor_ip,
                    &password,
                    &github_user,
                    &github_repo,
                    shadow_mode,
                )
                .await
            {
                eprintln!("[Phoenix] Persistence failed: {}", e);
            }
            persistent_done = true;
        }

        // ----- shutdown at 20:00 UTC -----
        if hour >= 20 {
            if spawned {
                println!("[Phoenix] Shutting down executor...");
                if let Err(e) = kill_bot(&executor_ip, &password, shadow_mode) {
                    eprintln!("[Phoenix] Kill error: {}", e);
                }
                spawned = false;
                persistent_done = false;
            }
        }

        // ----- ABORT_STRIKE check while executor is alive -----
        if spawned {
            if let Ok(abort) = check_abort_signal(&github_user, &github_repo).await {
                if abort {
                    println!("[Phoenix] ABORT signal received — killing bot!");
                    if let Err(e) = send_kill_signal(&executor_ip, &password, shadow_mode) {
                        eprintln!("[Phoenix] Abort kill error: {}", e);
                    }
                    std::process::exit(0);
                }
            }
        }

        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}
