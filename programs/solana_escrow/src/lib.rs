pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("8FZVSSDEVhDyN16LoCLDqs4bLXU7E8csjdFpQcpTmfrq");

#[program]
pub mod solana_escrow {
    use super::*;

    #[instruction(discriminator = 0)]
    pub fn make(ctx: Context<MakeAccounts>, seed: u64, deposit: u64, receive: u64) -> Result<()> {
        ctx.accounts.init_escrow(seed, receive, &ctx.bumps)?;
        ctx.accounts.deposit(deposit)
    }

    #[instruction(discriminator = 1)]
    pub fn take(ctx: Context<TakeAccounts>) -> Result<()> {
        ctx.accounts.deposit()?;
        ctx.accounts.withdraw_and_close_vault()
    }

    #[instruction(discriminator = 2)]
    pub fn refund(ctx: Context<RefundAccounts>) -> Result<()> {
        ctx.accounts.refund_and_close_vault()
    }
}
