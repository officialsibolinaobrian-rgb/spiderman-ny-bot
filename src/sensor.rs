use anyhow::{Result, anyhow};
use dashmap::DashMap;
use solana_pubsub_client::pubsub_client::PubsubClient;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::sleep;

pub struct WhirlpoolState {
    pub discriminant: u64,
    pub bump: u8,
    pub _padding: [u8; 7],
    pub token_a: Pubkey,
    pub token_b: Pubkey,
    pub liquidity: u128,
    pub sqrt_price: u128,
    pub last_updated: std::time::Instant,
    // … additional Orca fields omitted for brevity
}

impl Default for WhirlpoolState {
    fn default() -> Self {
        Self {
            last_updated: Instant::now(),
            discriminant: 0,
            bump: 0,
            _padding: [0; 7],
            token_a: Pubkey::default(),
            token_b: Pubkey::default(),
            liquidity: 0,
            sqrt_price: 0,
        }
    }
}

pub async fn start_wss_ingestor(
    wss_url: &str,
    pool_keys: Vec<Pubkey>,
    buffer: Arc<DashMap<Pubkey, WhirlpoolState>>,
    _strike_reserve: Arc<crate::request_manager::TokenBucket>,
) -> Result<()> {
    let mut subscriptions = Vec::new();

    for pool_key in pool_keys {
        let (sub, receiver) = PubsubClient::account_subscribe(wss_url, &pool_key, None)
            .map_err(|e| anyhow!("subscribe failed: {e}"))?;

        subscriptions.push(sub);

        let buf = buffer.clone();
        let pk = pool_key;

        tokio::task::spawn_blocking(move || loop {
            match receiver.recv() {
                Ok(_response) => {
                    // In this version we do not attempt to parse raw bytes;
                    // we simply note that the pool is alive.
                    buf.insert(pk, WhirlpoolState::default());
                }
                Err(_) => {
                    eprintln!("[Sensor] receiver error for {pk}; aborting stream");
                    break;
                }
            }
        });
    }

    // Keep the function alive so subscriptions are not dropped.
    loop {
        sleep(Duration::from_secs(3600)).await;
    }
}
