
use anchor_lang::{prelude::*, solana_program::entrypoint::ProgramResult};
use anchor_spl::{ token_interface::{Mint, TokenAccount, TokenInterface,transfer_checked}};
use crate::state::escrow::Escrow;
#[derive(Accounts)]
pub struct Make<'info> {

    #[account(
        mut
    )]
    pub maker:Signer<'info>,
    pub mint:InterfaceAccount<'info,Mint>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = maker
    )]
    pub maker_ata:InterfaceAccount<'info,TokenAccount>,
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow",mint.key().as_ref()],
        bump
    )]
    pub escrow:Account<'info,Escrow>,
    #[account(
        init,
        payer = maker,
        associated_token::mint = mint,
        associated_token::authority = escrow
    )]
    pub escrow_ata:InterfaceAccount<'info,TokenAccount>,


    pub associated_token_program:Program<'info,AssociatedToken>,
    pub token_program:Interface<'info,TokenInterface>,
    pub system_program:Program<'info,System>
}


impl<'info> Make<'info> {
    // So basically in this instruction we will transfer token from maker_ata to escrow_ata 
    pub fn initialize(&mut self,amount:u64)->ProgramResult{

        self.escrow.set_inner(Escrow{
            amount:amount,
            mint:self.mint.key(),
            maker:*self.maker.key,
            bump:self.escrow.bump
        });
        Ok(())
    }

    pub fn transfer(&mut self,amount:u64)->ProgramResult{


        let transfer_acc = TransferChecked {
            from:self.maker_ata.to_account_info(),
            mint:self.mint.to_account_info(),
            to:self.escrow_ata.to_account_info(),
            authority:self.maker.to_account_info()
        };

        let cpi_program = self.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, transfer_acc);
        transfer_checked(cpi_ctx, amount, self.mint.decimals);

        Ok(())
    }
}