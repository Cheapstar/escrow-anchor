

use anchor_lang::prelude::*;
use anchor_spl::{ associated_token::AssociatedToken,token_interface::{Mint, TokenAccount, TokenInterface,transfer_checked,CloseAccount,close_account,TransferChecked}};
use crate::state::escrow::Escrow;


// this is doing maker_ata_a to vault
#[derive(Accounts)]
pub struct Refund<'info> {

    #[account(
        mut
    )]
    pub maker:Signer<'info>,

    pub mint_a:InterfaceAccount<'info,Mint>,

    pub mint_b:InterfaceAccount<'info,Mint>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker
    )]
    pub maker_ata_a:InterfaceAccount<'info,TokenAccount>,

    #[account(
        mut,
        close = maker,
        seeds = [b"escrow",mint_a.key().as_ref(),mint_b.key().as_ref(),maker.key().as_ref()],
        bump = escrow.bump
    )]
    pub escrow:Account<'info,Escrow>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault:InterfaceAccount<'info,TokenAccount>,


    pub associated_token_program:Program<'info,AssociatedToken>,
    pub token_program:Interface<'info,TokenInterface>,
    pub system_program:Program<'info,System>
}


impl<'info> Refund<'info> {

    pub fn refund_and_close(&mut self)->Result<()>{

        let signer_seeds: [&[&[u8]]; 1] = [&[
            b"escrow",self.mint_a.to_account_info().key.as_ref(),self.mint_b.to_account_info().key.as_ref(),self.maker.to_account_info().key.as_ref(), &[self.escrow.bump]
        ]];
        let transfer_acc = TransferChecked {
            from:self.vault.to_account_info(),
            mint:self.mint_a.to_account_info(),
            to:self.maker_ata_a.to_account_info(),
            authority:self.maker.to_account_info()
        };

        let cpi_program = self.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, transfer_acc,&signer_seeds);
        transfer_checked(cpi_ctx, self.escrow.amount, self.mint_a.decimals);


        let cpi_accounts = CloseAccount {
            account : self.vault.to_account_info(),
            destination:self.maker.to_account_info(),
            authority:self.escrow.to_account_info()
        };
     let cpi_program = self.token_program.to_account_info();

        close_account(CpiContext::new_with_signer(cpi_program, cpi_accounts, &signer_seeds));
        Ok(())
    }
}