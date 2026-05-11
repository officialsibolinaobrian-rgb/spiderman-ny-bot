use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_spl::token::{Token, TokenAccount};

pub const PROGRAM_STATE_SEED: &[u8] = b"program-state";
pub const TURING_LOCK_DURATION_SLOTS: u64 = 10;

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized.")]
    Unauthorized,
    #[msg("Turing lock already active.")]
    LockAlreadyActive,
    #[msg("No active turing lock.")]
    NoActiveLock,
    #[msg("Turing lock duration not yet elapsed.")]
    LockNotExpired,
    #[msg("Loss detected: final balance not greater than initial.")]
    LossDetected,
}

#[account]
pub struct ProgramState {
    pub authority: Pubkey,
    pub bump: u8,
    pub turing_lock_start_slot: Option<u64>,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + 32 + 1 + 9,
        seeds = [PROGRAM_STATE_SEED],
        bump
    )]
    pub program_state: Account<'info, ProgramState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct FlashSwap<'info> {
    #[account(has_one = authority)]
    pub program_state: Account<'info, ProgramState>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct RentScavenge<'info> {
    #[account(mut, has_one = authority)]
    pub program_state: Account<'info, ProgramState>,
    pub authority: Signer<'info>,

    #[account(mut)]
    pub token_account: Account<'info, TokenAccount>,
    /// CHECK: destination for rent SOL
    #[account(mut)]
    pub rent_destination: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct StartTuringLock<'info> {
    #[account(mut, has_one = authority)]
    pub program_state: Account<'info, ProgramState>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct CompleteTuringLock<'info> {
    #[account(mut, has_one = authority)]
    pub program_state: Account<'info, ProgramState>,
    pub authority: Signer<'info>,
}

declare_id!("9CwiHXJyHdcxeeHK2XhSCT5f5ZjfgfV4WwSrFH6rAj2Q");

#[program]
pub mod zero_risk_arb {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let state = &mut ctx.accounts.program_state;
        state.authority = ctx.accounts.authority.key();
        state.bump = ctx.bumps.program_state;
        state.turing_lock_start_slot = None;
        msg!("Program initialized with authority {}", ctx.accounts.authority.key());
        Ok(())
    }

    pub fn flash_swap(ctx: Context<FlashSwap>) -> Result<()> {
        let authority_info = ctx.accounts.authority.to_account_info();
        let initial_balance = authority_info.lamports();

        // ---------- placeholder swap logic ----------
        msg!("Flash swap executing (placeholder).");

        let final_balance = authority_info.lamports();

        require!(
            final_balance > initial_balance,
            ErrorCode::LossDetected
        );

        msg!(
            "Flash swap succeeded: initial {} lamports, final {} lamports.",
            initial_balance,
            final_balance
        );
        Ok(())
    }

    pub fn rent_scavenge(ctx: Context<RentScavenge>) -> Result<()> {
        let state = &ctx.accounts.program_state;
        let program_state_bump = state.bump;
        let seeds = &[PROGRAM_STATE_SEED, &[program_state_bump]];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = anchor_spl::token::CloseAccount {
            account: ctx.accounts.token_account.to_account_info(),
            destination: ctx.accounts.rent_destination.to_account_info(),
            authority: ctx.accounts.program_state.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
        anchor_spl::token::close_account(cpi_ctx)?;

        msg!("Token account closed and rent reclaimed.");
        Ok(())
    }

    pub fn start_turing_lock(ctx: Context<StartTuringLock>) -> Result<()> {
        let state = &mut ctx.accounts.program_state;
        require!(state.turing_lock_start_slot.is_none(), ErrorCode::LockAlreadyActive);
        let clock = Clock::get()?;
        state.turing_lock_start_slot = Some(clock.slot);
        msg!("Turing lock started at slot {}", clock.slot);
        Ok(())
    }

    pub fn complete_turing_lock(ctx: Context<CompleteTuringLock>) -> Result<()> {
        let state = &mut ctx.accounts.program_state;
        require!(state.turing_lock_start_slot.is_some(), ErrorCode::NoActiveLock);
        let start_slot = state.turing_lock_start_slot.unwrap();
        let clock = Clock::get()?;
        require!(
            clock.slot.saturating_sub(start_slot) >= TURING_LOCK_DURATION_SLOTS,
            ErrorCode::LockNotExpired
        );
        state.turing_lock_start_slot = None;
        msg!("Turing lock completed.");
        Ok(())
    }
}
