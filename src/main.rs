mod sensor;
mod request_manager;
mod manifest;
mod iron_spider;

use anyhow::Result;
use anyhow::anyhow;
use chrono::Utc;
use chrono::Timelike;
use dashmap::DashMap;
use dotenv::dotenv;
use request_manager::TokenBucket;
use serde_json::Value;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;
use std::{env, str::FromStr, sync::Arc, time::Duration};
use reqwest;
use base64;
use base64::Engine;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let rpc_url = env::var("HELIUS_RPC_URL")
        .expect("FATAL: HELIUS_RPC_URL must be set in .env");
    let wss_url = env::var("HELIUS_WSS_URL")
        .expect("FATAL: HELIUS_WSS_URL must be set in .env");
    let burner_key = env::var("BURNER_PRIVATE_KEY")
        .expect("FATAL: BURNER_PRIVATE_KEY must be set in .env");

    println!("========================================");
    println!("BOT IGNITED (Phase 1 – Sensor & Matrix).");
    println!("Target RPC:  {}", rpc_url);
    println!("Vault Status: SECURE.");
    println!("========================================");

    // ------------- Dynamic pool selection (fallback to hardcoded) -------------
    let target_pools = fetch_dynamic_targets().await.unwrap_or_else(|err| {
        eprintln!("[DynamicTargets] Falling back to hardcoded pools: {:?}", err);
        vec![
            Pubkey::from_str("Czfq3kRpfgR3vHFBTaZQNAsZAPSSFtFYZRFDEwWt5W7V").unwrap(),
            Pubkey::from_str("9DES6vqMkEa5XGko55aYFNyEfjuvPbJXHkzz1BNZgVL").unwrap(),
            Pubkey::from_str("5Z66YYYaTmmx1R4mATAGLcojDSaYZgBsUEMFjGaXc75z").unwrap(),
        ]
    });
    println!("[DynamicTargets] Selected pools: {:?}", target_pools);

    // ----------------- RAM Matrix (global brain) -----------------
    let brain: Arc<DashMap<Pubkey, sensor::WhirlpoolState>> = Arc::new(DashMap::new());

    // ---- Token‑bucket (strike reserve) – max 2 calls, refill every 5 s ----
    let bucket = TokenBucket::new(2, Duration::from_secs(5));
    let _strike_reserve = Arc::new(bucket); // will be shared with sensor later

    // ----------- Launch the zero‑copy WSS ingestor in the background -----------
    let ingestor_brain = brain.clone();
    let ingestor_reserve = Arc::clone(&_strike_reserve);
    let ingestor_pools = target_pools.clone();
    let _ingestor_handle = tokio::spawn(async move {
        if let Err(e) = sensor::start_wss_ingestor(&wss_url, ingestor_pools, ingestor_brain, ingestor_reserve).await
        {
            eprintln!("[Sensor] Fatal error: {:?}", e);
        }
    });

    // ------- Phase 3: Statistical Crucible (Shadow‑Mode Verification) -------
    println!("[Phase 3] Running Statistical Crucible (100 Shadow Strikes)…");
    let crucible_passed = manifest::run_shadow_crucible().await?;
    if !crucible_passed {
        eprintln!("[ALPHA VERIFICATION FAILED - HALTING]");
        std::process::exit(1);
    }
    println!("[Phase 3] Crucible PASSED – proceeding to Live Fire.");

    // ------- Phase 4: Arm the Iron Spider (session window + balance shields) -------
    let burner_keypair = Keypair::from_base58_string(&burner_key);
    let wallet_pubkey = burner_keypair.pubkey();
    let spider = iron_spider::IronSpider::new(&rpc_url, wallet_pubkey)?;

    println!("[Phase 4] Iron Spider armed. Entering live fire loop…");

    let shadow_mode = env::var("SHADOW_MODE")
        .expect("FATAL: SHADOW_MODE must be set in .env") == "true";

    // ---------- Main execution loop ----------
    loop {
        // Phase 4: soft-check session window (sleep 60s if outside)
        if !is_within_session_window() {
            println!("[IronSpider] Outside session window, sleeping 60s...");
            tokio::time::sleep(Duration::from_secs(60)).await;
            continue;
        }

        // Phase 4: verify capital floor before evaluating any arbitrage
        let balance = spider.rpc_client.get_balance(&spider.wallet)?;
        verify_capital_floor(balance);

        // Retain records with last_update within last 15 minutes (900 seconds)
        brain.retain(|_, state| state.last_updated.elapsed().as_secs() < 900);

        // Scan the global brain for profitable Whirlpool signals
        for entry in brain.iter() {
            let pool_key = entry.key();
            let state = entry.value();

            // Restrict scanning to the currently selected pools
            if !target_pools.contains(pool_key) {
                continue;
            }

            // Placeholder profit for demonstration; in full bot evaluate actual profit.
            let profit_lamports: u64 = 1_000;

            // Build versioned transaction shadow (no real tip added here).
            let vtx = manifest::JitoPayloadBuilder::build_shadow_transaction(&state);

            // Compute Jito tip with floor 200 000 lamports
            let tip_lamports = spider.evaluate_tip(profit_lamports).max(200_000);

            // --- Shadow mode gate ---
            if shadow_mode {
                println!(
                    "[SHADOW STRIKE] would have fired to Helius... (tip {} lamports)",
                    tip_lamports
                );
            } else {
                let sender_url = "http://ewr-sender.helius-rpc.com/fast";
                let client = reqwest::Client::new();

                let serialized_tx = bincode::serialize(&vtx)
                    .expect("Failed to serialize transaction");
                let encoded_tx = base64::engine::general_purpose::STANDARD.encode(&serialized_tx);

                let payload = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "sendTransaction",
                    "params": [
                        encoded_tx,
                        {
                            "encoding": "base64",
                            "skipPreflight": true,
                            "maxRetries": 0,
                            "tip": tip_lamports
                        }
                    ]
                });

                println!(
                    "[Main] Firing to Helius/Jito dual-route (NY edge) with tip {} lamports...",
                    tip_lamports
                );
                let _ = client.post(sender_url).json(&payload).send().await;
            }
        }

        tokio::time::sleep(Duration::from_secs(30)).await;
        println!("[Main] RAM matrix size: {}", brain.len());
    }
}

// ── Phase 4 helpers (eventually moved to iron_spider) ──

fn is_within_session_window() -> bool {
    const START_HOUR: u32 = 13; // 21:00 PHT (13:00 UTC)
    const END_HOUR: u32 = 20;
    let hour = Utc::now().hour();
    hour >= START_HOUR && hour < END_HOUR
}

fn verify_capital_floor(balance: u64) {
    const MIN_BALANCE_LAMPORTS: u64 = 2_000_000;
    if balance < MIN_BALANCE_LAMPORTS {
        eprintln!(
            "[IronSpider] Wallet balance below floor ({} < {}) – exiting.",
            balance, MIN_BALANCE_LAMPORTS
        );
        std::process::exit(1);
    }
}

// ── Dynamic pool selection ──

async fn fetch_dynamic_targets() -> Result<Vec<Pubkey>> {
    const BLACKLISTED_TOKEN_ADDRESSES: &[&str] = &[
        "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", // USDC
        "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB", // USDT
        "JUPyiwrYJFskUPiHa7hkeR8VUtAeFoSYbKedZNsDvCN", // JUP
        "J1toso1uKxCUj4sQ8oM2bWp6YvQ62t9Y2uA1p4F2N5M", // JitoSOL
        "mSoLzYCxHdYgdzU16g5QSh3i5K3z3KZK7ytfqcJm7So", // mSOL
    ];

    let url = "https://api.dexscreener.com/latest/dex/tokens/So11111111111111111111111111111111111111112";
    let resp = reqwest::get(url).await?;
    let json: Value = resp.json().await?;

    let pairs = json["pairs"].as_array()
        .ok_or_else(|| anyhow!("Expected 'pairs' array in dexscreener response"))?;

    let mut orca_pairs: Vec<(String, f64)> = Vec::new();

    for pair in pairs {
        let dex_id = pair["dexId"].as_str().unwrap_or("");
        if dex_id != "orca" {
            continue;
        }

        let base = pair["baseToken"]["address"].as_str().unwrap_or("");
        let quote = pair["quoteToken"]["address"].as_str().unwrap_or("");

        if BLACKLISTED_TOKEN_ADDRESSES.contains(&base)
            || BLACKLISTED_TOKEN_ADDRESSES.contains(&quote)
        {
            continue;
        }

        let pair_addr = pair["pairAddress"].as_str().unwrap_or("");
        if pair_addr.is_empty() {
            continue;
        }

        let volume = pair["volume"]["h24"].as_f64().unwrap_or(0.0);
        if volume > 0.0 {
            orca_pairs.push((pair_addr.to_string(), volume));
        }
    }

    orca_pairs.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let top_pairs: Vec<Pubkey> = orca_pairs
        .into_iter()
        .take(3)
        .map(|(addr, _)| {
            Pubkey::from_str(&addr).expect("Failed to parse pool pubkey from Dexscreener")
        })
        .collect();

    if top_pairs.is_empty() {
        return Err(anyhow!("No eligible Orca SOL pairs after filtering"));
    }

    Ok(top_pairs)
}
