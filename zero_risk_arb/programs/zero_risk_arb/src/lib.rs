pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("9CwiHXJyHdcxeeHK2XhSCT5f5ZjfgfV4WwSrFH6rAj2Q");

#[program]
pub mod zero_risk_arb {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::handler(ctx)
    }
}
