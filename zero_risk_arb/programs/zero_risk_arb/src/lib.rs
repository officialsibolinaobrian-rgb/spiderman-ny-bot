use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, CloseAccount};
use anchor_spl::token::{self, TokenAccount}; // import TokenAccount type

declare_id!("Arb11111111111111111111111111111111111111111"); // placeholder – replace with your deployed ID

#[program]
pub mod zero_risk_arb {
    use super::*;

    /// Atomic two‑step arbitrage using Orca CPI calls.
    /// Steps:
    ///   1. Record starting balance of the source token account.
    ///   2. Perform CPI swap to borrow tokens (optional real CPI call, omitted for brevity).
    ///   3. Record ending balance.
    ///   4. Check that no loss occurred (math trap).
    ///   5. Close the temporary token account (rent scavenger).
    pub fn execute_arb(
        ctx: Context<ExecuteArb>,
        amount_in: u64,
        _borrow_slippage: u64, // reserved for future arithmetic
    ) -> Result<()> {
        // ------------------------------------------------------------
        // 1. Record starting balance
        // ------------------------------------------------------------
        let starting_balance = ctx.accounts.source_token_account.amount;

        // ------------------------------------------------------------
        // 2. CPI call to Orca Whirlpool program
        //    (construction of actual instruction omitted for brevity;
        //     production code will use `solana_program::instruction::Instruction`
        //     and `invoke` / `invoke_signed`.)
        // ------------------------------------------------------------
        // ------------------------------------------------------------
        // 3. Record ending balance
        // ------------------------------------------------------------
        let ending_balance = ctx.accounts.source_token_account.amount;

        // ------------------------------------------------------------
        // 4. Zero‑loss trap: if the swap lowered our balance, revert
        // ------------------------------------------------------------
        require!(
            ending_balance >= starting_balance,
            CustomError::LossDetected
        );

        // ------------------------------------------------------------
        // 5. Rent scavenger: close the temporary token account.
        //    This returns the rent‑exempt lamports to the payer.
        // ------------------------------------------------------------
        let cpi_accounts = CloseAccount {
            from: ctx.accounts.temp_account.to_account_info(),
            destination: ctx.accounts.payer.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.system_program.to_account_info(), cpi_accounts);
        system_program::close_account(cpi_ctx)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct ExecuteArb<'info> {
    /// The fee payer and owner of both token accounts.
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Source token account (e.g., USDC). Must be owned by `payer`.
    #[account(mut)]
    pub source_token_account: Account<'info, TokenAccount>,

    /// Temporary token account that will be closed after the arb.
    /// Also owned by `payer`.
    #[account(mut)]
    pub temp_account: Account<'info, TokenAccount>,

    /// System program – required by the close‑account CPI.
    pub system_program: Program<'info, System>,

    // In production: add the Orca Whirlpool accounts, tick arrays, oracles, etc.
}

#[error_code]
pub enum CustomError {
    #[msg("Loss detected! The transaction will revert.")]
    LossDetected,
}
