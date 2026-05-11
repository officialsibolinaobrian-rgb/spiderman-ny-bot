use dashmap::DashMap;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::sensor::WhirlpoolState;

/// Always‑available “RAM matrix” of pool state.
pub type GlobalBrain = Arc<DashMap<Pubkey, WhirlpoolState>>;

/// Simple token‑bucket for rate‑limiting Helius API calls.
/// Keeps a small “strike reserve” so burst requests succeed instantly.
pub struct TokenBucket {
    tokens_available: u32,
    capacity: u32,
    refill_interval: Duration,
    last_refill: Instant,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_every: Duration) -> Self {
        Self {
            tokens_available: capacity,
            capacity,
            refill_interval: refill_every,
            last_refill: Instant::now(),
        }
    }

    /// Attempt to consume one token.
    /// Returns `true` if the request can be made; `false` if the bucket is empty.
    pub fn try_acquire(&mut self) -> bool {
        self.refill();
        if self.tokens_available == 0 {
            return false;
        }
        self.tokens_available -= 1;
        true
    }

    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill);
        let intervals = elapsed.as_secs_f64() / self.refill_interval.as_secs_f64();
        let tokens_to_add = (intervals as u32) * 1; // refill 1 token per interval
        if tokens_to_add > 0 {
            self.tokens_available = (self.tokens_available + tokens_to_add).min(self.capacity);
            self.last_refill = now;
        }
    }
}
