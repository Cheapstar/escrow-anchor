#![allow(unexpected_cfgs)]
#![allow(deprecated)]

use anchor_lang::prelude::*;
mod state;
mod instructions;
mod tests;
mod error;
use instructions::*;

declare_id!("Fo2BNUqNcVqDGCfgTbPAz7edYSsKVz84Vwr1g55SSPtR");

#[program]
pub mod escrow_anchor {

    use super::*;

    pub fn make(ctx: Context<Make>,amount:u64,seed:u64) -> Result<()> {
        ctx.accounts.initialize(amount,seed,&ctx.bumps);
        ctx.accounts.transfer(amount);
        Ok(())
    }
    pub fn take(ctx: Context<Take>) -> Result<()> {
        ctx.accounts.deposit();
        ctx.accounts.withdraw_and_close_account();
        Ok(())
    }
    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        ctx.accounts.refund_and_close();
        Ok(())
    }
}


