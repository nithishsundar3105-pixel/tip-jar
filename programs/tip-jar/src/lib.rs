use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("G3L6fMjgNWk8weDxnXhU9PeCn6f1p9Cti6ZUCFmcJ71g");

#[program]
pub mod tip_jar {
    use super::*;

    pub fn tip (ctx: Context<SendSol>, amount: u64) -> Result<()> {
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.sender.to_account_info(),
                to: ctx.accounts.recipient.to_account_info(),
            },
        );
        transfer(cpi_ctx, amount)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct SendSol<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,
    /// CHECK: 
    #[account(mut)]
    pub recipient: AccountInfo<'info>,
    pub system_program : Program<'info, System>,
}