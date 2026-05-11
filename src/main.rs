mod sensor;
mod request_manager;

use anyhow::Result;
use dashmap::DashMap;
use dotenv::dotenv;
use request_manager::TokenBucket;
use solana_sdk::pubkey::Pubkey;
use std::{env, str::FromStr, sync::Arc};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let rpc_url = env::var("HELIUS_RPC_URL")
        .expect("FATAL: HELIUS_RPC_URL must be set in .env");
    let wss_url = env::var("HELIUS_WSS_URL")
        .expect("FATAL: HELIUS_WSS_URL must be set in .env");
    let burner_key = env::var("BURNER_PRIVATE_KEY")
        .expect("FATAL: BURNER_PRIVATE_KEY must be set");

    println!("========================================");
    println!("BOT IGNITED (Phase 1 – Sensor & Matrix).");
    println!("Target RPC:  {}", rpc_url);
    println!("Vault Status: SECURE.");
    println!("========================================");

    // ----------------- RAM Matrix (global brain) -----------------
    let brain: Arc<DashMap<Pubkey, sensor::WhirlpoolState>> = Arc::new(DashMap::new());

    // ---- Token‑bucket (strike reserve) – max 2 calls, refill every 5 s ----
    let mut bucket = TokenBucket::new(2, Duration::from_secs(5));
    let _strike_reserve = Arc::new(bucket); // will be shared with sensor later

    // ---------- Hard‑coded set of 3 long‑tail Orca pools (example) ----------
    let target_pools = vec![
        Pubkey::from_str("Czfq3kRpfgR3vHFBTaZQNAsZAPSSFtFYZRFDEwWt5W7V").unwrap(), // placeholder
        Pubkey::from_str("9DES6vqMkEa5XGko55aYFNyEfjuvPbJXHkzz1BNZgVL").unwrap(),
        Pubkey::from_str("5Z66YYYaTmmx1R4mATAGLcojDSaYZgBsUEMFjGaXc75z").unwrap(),
    ];

    // ----------- Launch the zero‑copy WSS ingestor in the background -----------
    let ingestor_brain = brain.clone();
    let _ingestor_handle = tokio::spawn(async move {
        if let Err(e) =
            sensor::start_wss_ingestor(&wss_url, target_pools, ingestor_brain, _strike_reserve).await
        {
            eprintln!("[Sensor] Fatal error: {:?}", e);
        }
    });

    // Main thread could idle, periodically log, or await a shutdown signal.
    // For now we just keep the process alive.
    loop {
        tokio::time::sleep(Duration::from_secs(30)).await;
        println!("[Main] RAM matrix size: {}", brain.len());
    }
}
