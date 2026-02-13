use anchor_lang::prelude::*;
mod state;
mod instructions;
declare_id!("Fo2BNUqNcVqDGCfgTbPAz7edYSsKVz84Vwr1g55SSPtR");

#[program]
pub mod escrow_anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}


