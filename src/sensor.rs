use anyhow::{Result, anyhow};
use dashmap::DashMap;
use solana_pubsub_client::pubsub_client::{PubsubClient, PubsubClientSubscription};
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct WhirlpoolState {
    pub discriminant: u64,
    pub bump: u8,
    pub _padding: [u8; 7],
    pub token_a: Pubkey,
    pub token_b: Pubkey,
    pub liquidity: u128,
    pub sqrt_price: u128,
    // … additional Orca fields omitted for brevity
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
