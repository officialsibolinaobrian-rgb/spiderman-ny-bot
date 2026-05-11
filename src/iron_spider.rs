use anyhow::{Result, anyhow};
use chrono::Utc;
use chrono::Timelike;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;

const MIN_BALANCE_LAMPORTS: u64 = 2_000_000; // 0.002 SOL
const OPERATIONAL_START_HOUR_UTC: u32 = 13;
const OPERATIONAL_END_HOUR_UTC: u32 = 21; // exclusive, so must be < 21

pub struct IronSpider {
    pub rpc_client: RpcClient,
    pub wallet: Pubkey,
}

impl IronSpider {
    pub fn new(rpc_url: &str, wallet: Pubkey) -> Result<Self> {
        Ok(Self {
            rpc_client: RpcClient::new(rpc_url.to_string()),
            wallet,
        })
    }

    /// Hard‑kill the bot if any guard fails.
    pub async fn guard(&self) -> Result<()> {
        self.check_operational_window()?;
        self.check_wallet_balance().await?;
        Ok(())
    }

    fn check_operational_window(&self) -> Result<()> {
        let now_utc = Utc::now();
        let hour = now_utc.hour();
        if hour < OPERATIONAL_START_HOUR_UTC || hour >= OPERATIONAL_END_HOUR_UTC {
            eprintln!(
                "[IronSpider] Out of operational window (UTC {}-{}) – exiting.",
                OPERATIONAL_START_HOUR_UTC, OPERATIONAL_END_HOUR_UTC
            );
            std::process::exit(1);
        }
        Ok(())
    }

    async fn check_wallet_balance(&self) -> Result<()> {
        let balance = self.rpc_client.get_balance(&self.wallet)?;
        if balance < MIN_BALANCE_LAMPORTS {
            eprintln!(
                "[IronSpider] Wallet balance below threshold ({} < {}) – exiting.",
                balance, MIN_BALANCE_LAMPORTS
            );
            std::process::exit(1);
        }
        Ok(())
    }

    /// Dynamic Jito tip calculation based on profit size.
    /// Returns suggested tip in lamports.
    pub fn evaluate_tip(&self, profit_lamports: u64) -> u64 {
        match profit_lamports {
            0..=999 => 500,                          // Mosquito
            1_000..=4_999 => 2_000,                  // Spider
            5_000..=9_999 => 5_000,                  // Predator
            10_000..=49_999 => 10_000,               // Whale
            _ => 20_000,                             // WhalePlus
        }
    }
}
