use anyhow::{anyhow, Result};
use chrono::{Timelike, Utc};
use dotenv::dotenv;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use ssh2::Session;
use std::fs;
use std::io::Read;
use std::net::TcpStream;
use std::time::Duration;

const INSTANCE_FILE: &str = "/tmp/phoenix_subid.txt";
const GITHUB_RAW_BASE: &str = "https://raw.githubusercontent.com";

// ---------------------------------------------------------------------------
//  Helpers
// ---------------------------------------------------------------------------

fn load_env() -> (String, String, String, String, String) {
    dotenv().ok();
    let api_key = std::env::var("VULTR_API_KEY").expect("VULTR_API_KEY missing");
    let startup_id = std::env::var("VULTR_STARTUP_ID").expect("VULTR_STARTUP_ID missing");
    let github_user = std::env::var("GITHUB_USERNAME").expect("GITHUB_USERNAME missing");
    let github_repo = std::env::var("GITHUB_REPO").expect("GITHUB_REPO missing");
    let root_password = std::env::var("EXECUTOR_ROOT_PASSWORD")
        .expect("EXECUTOR_ROOT_PASSWORD missing");
    (api_key, startup_id, github_user, github_repo, root_password)
}

fn vultr_headers(api_key: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let auth = format!("Bearer {}", api_key);
    headers.insert(AUTHORIZATION, HeaderValue::from_str(&auth).unwrap());
    headers
}

// ---------------------------------------------------------------------------
//  Vultr instance lifecycle
// ---------------------------------------------------------------------------

async fn create_instance(api_key: &str, startup_id: &str) -> Result<String> {
    let region = std::env::var("VULTR_REGION").expect("VULTR_REGION missing");
    let plan_id = std::env::var("VULTR_PLAN_ID").expect("VULTR_PLAN_ID missing");

    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "region": region,
        "plan": plan_id,
        "ddos_protection": true,
        "enable_ipv6": false,
        "startup_script_id": startup_id,
        "label": "spiderman-executor"
    });
    let resp = client
        .post("https://api.vultr.com/v2/instances")
        .headers(vultr_headers(api_key))
        .json(&body)
        .send()
        .await?;
    let json: serde_json::Value = resp.json().await?;
    let subid = json["instance"]["id"]
        .as_str()
        .ok_or_else(|| anyhow!("missing instance id"))?
        .to_string();
    fs::write(INSTANCE_FILE, &subid)?;
    println!("[Phoenix] Created instance {}", subid);
    Ok(subid)
}

async fn delete_instance(api_key: &str, subid: &str) -> Result<()> {
    let client = reqwest::Client::new();
    let url = format!("https://api.vultr.com/v2/instances/{}", subid);
    let resp = client
        .delete(&url)
        .headers(vultr_headers(api_key))
        .send()
        .await?;
    if resp.status().is_success() {
        println!("[Phoenix] Destroyed instance {}", subid);
        let _ = fs::remove_file(INSTANCE_FILE);
    } else {
        eprintln!(
            "[Phoenix] Failed to delete instance {}: {}",
            subid,
            resp.status()
        );
    }
    Ok(())
}

async fn get_instance_ip(api_key: &str, subid: &str) -> Result<String> {
    let client = reqwest::Client::new();
    let url = format!("https://api.vultr.com/v2/instances/{}", subid);
    let resp = client
        .get(&url)
        .headers(vultr_headers(api_key))
        .send()
        .await?;
    let json: serde_json::Value = resp.json().await?;
    let ip = json["instance"]["main_ip"]
        .as_str()
        .ok_or_else(|| anyhow!("missing main_ip"))?
        .to_string();
    Ok(ip)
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

// ---------------------------------------------------------------------------
//  Persistence (state sync to GitHub)
// ---------------------------------------------------------------------------

async fn persistence_task(
    api_key: &str,
    password: &str,
    github_user: &str,
    github_repo: &str,
) -> Result<()> {
    let subid = match fs::read_to_string(INSTANCE_FILE) {
        Ok(s) => s.trim().to_string(),
        Err(_) => {
            eprintln!("[Phoenix] No instance file; skipping persistence.");
            return Ok(());
        }
    };
    let ip = get_instance_ip(api_key, &subid).await?;

    let pat = std::env::var("GITHUB_PAT").expect("GITHUB_PAT missing");
    let cmds = format!(
        "cd /root && git add manifest.log manifest.json && git commit -m 'Daily session sync' && git push https://{}:{}@github.com/{}/{}.git main",
        github_user, pat, github_user, github_repo
    );
    let output = ssh_execute(&ip, password, &cmds)?;
    println!("[Phoenix] Persistence output: {}", output);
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

fn send_kill_signal(ip: &str, password: &str) -> Result<()> {
    let cmd = "pkill -f zero_risk_arb-cli || true; pkill -f sniper_bot || true";
    let output = ssh_execute(ip, password, cmd)?;
    println!("[Phoenix] Kill signal output: {}", output);
    Ok(())
}

// ---------------------------------------------------------------------------
//  Main loop — 24/7 lifecycle manager on Server 1
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<()> {
    let (api_key, startup_id, github_user, github_repo, password) = load_env();
    let mut spawned = false;
    let mut persistent_done = false;

    loop {
        let now = Utc::now();
        let hour = now.hour();
        let minute = now.minute();

        // ----- spawn at 13:00 UTC -----
        if hour == 13 && !spawned {
            println!("[Phoenix] Spawning executor node...");
            match create_instance(&api_key, &startup_id).await {
                Ok(subid) => {
                    println!("[Phoenix] Spawned instance {}", subid);
                    spawned = true;
                }
                Err(e) => eprintln!("[Phoenix] Failed to spawn: {}", e),
            }
        }

        // ----- persistence at 19:58 UTC -----
        if hour == 19 && minute == 58 && !persistent_done {
            println!("[Phoenix] Executing persistence...");
            if let Err(e) =
                persistence_task(&api_key, &password, &github_user, &github_repo).await
            {
                eprintln!("[Phoenix] Persistence failed: {}", e);
            }
            persistent_done = true;
        }

        // ----- destroy at 20:00 UTC -----
        if hour >= 20 {
            if spawned {
                let subid = match fs::read_to_string(INSTANCE_FILE) {
                    Ok(s) => s.trim().to_string(),
                    Err(_) => String::new(),
                };
                if !subid.is_empty() {
                    if let Err(e) = delete_instance(&api_key, &subid).await {
                        eprintln!("[Phoenix] Delete error: {}", e);
                    }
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
                    let subid = match fs::read_to_string(INSTANCE_FILE) {
                        Ok(s) => s.trim().to_string(),
                        Err(_) => String::new(),
                    };
                    if !subid.is_empty() {
                        if let Ok(ip) = get_instance_ip(&api_key, &subid).await {
                            let _ = send_kill_signal(&ip, &password);
                        }
                    }
                    std::process::exit(0);
                }
            }
        }

        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}
