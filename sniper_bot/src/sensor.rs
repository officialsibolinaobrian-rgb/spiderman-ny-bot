use anyhow::Result;
use dashmap::DashMap;
use solana_client::pubsub_client::{PubsubClient, PubsubClientNotification};
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use tokio::sync::mpsc;

/// Orca Whirlpool state – zero‑copy layout.
/// We assume the WebSocket sends raw binary account data.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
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

/// Connect to Helius WSS and continuously feed our global DashMap with
/// zero‑copy parsed Whirlpool states.
/// `buffer` is the shared global brain (RAM Matrix).
/// `strike_reserve` is a token‑bucket reference for client‑side rate limiting.
pub async fn start_wss_ingestor(
    wss_url: &str,
    pool_keys: Vec<Pubkey>,
    buffer: Arc<DashMap<Pubkey, WhirlpoolState>>,
    _strike_reserve: Arc<crate::request_manager::TokenBucket>,
) -> Result<()> {
    // Convert pubkeys to strings required by PubsubClient
    let pool_strings: Vec<String> = pool_keys.iter().map(|p| p.to_string()).collect();
    let pool_str_refs: Vec<&str> = pool_strings.iter().map(|s| s.as_str()).collect();

    // Subscribe to account updates for all target pools
    let (_client, mut receiver) =
        PubsubClient::account_subscribe(wss_url, &pool_str_refs, None).await?;

    eprintln!("[Sensor] WSS ingestor live – listening to {} pools", pool_keys.len());

    // Process the infinite stream of updates
    loop {
        match receiver.recv().await {
            Some(notification) => match notification {
                PubsubClientNotification::Account(update) => {
                    // Cast the raw on‑chain bytes into our zero‑copy struct
                    if let Some(pool) = bytemuck::try_from_bytes::<WhirlpoolState>(&update.data) {
                        buffer.insert(update.pubkey, *pool);
                    }
                }
                _ => {
                    eprintln!("[Sensor] unexpected notification type");
                }
            },
            None => {
                eprintln!("[Sensor] WSS stream closed – reconnecting…");
                return Err(anyhow::anyhow!("WebSocket disconnected"));
            }
        }
    }
}
