use crate::state::escrow::Escrow;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        close_account, transfer_checked, CloseAccount, Mint, TokenAccount, TokenInterface,
        TransferChecked,
    },
};

// this is doing maker_ata_a to vault
#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    pub mint_a: InterfaceAccount<'info, Mint>,

    pub mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker
    )]
    pub maker_ata_a: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        close = maker,
        seeds = [b"escrow",mint_a.key().as_ref(),mint_b.key().as_ref(),maker.key().as_ref()],
        bump = escrow.bump
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> Refund<'info> {
    pub fn refund_and_close(&mut self) -> Result<()> {
        let bump = self.escrow.bump;

        let mint_a_key = self.mint_a.key();
        let mint_b_key = self.mint_b.key();
        let maker_key = self.maker.key();

        let seeds = &[
            b"escrow",
            mint_a_key.as_ref(),
            mint_b_key.as_ref(),
            maker_key.as_ref(),
            &[bump],
        ];

        let signer_seeds = &[&seeds[..]];
        let transfer_acc = TransferChecked {
            from: self.vault.to_account_info(),
            mint: self.mint_a.to_account_info(),
            to: self.maker_ata_a.to_account_info(),
            authority: self.escrow.to_account_info(),
        };

        let cpi_program = self.token_program.to_account_info();
        let cpi_ctx = CpiContext::new_with_signer(cpi_program, transfer_acc, signer_seeds);
        transfer_checked(cpi_ctx, self.escrow.amount, self.mint_a.decimals)?;

        let cpi_accounts = CloseAccount {
            account: self.vault.to_account_info(),
            destination: self.maker.to_account_info(),
            authority: self.escrow.to_account_info(),
        };
        let cpi_program = self.token_program.to_account_info();

        close_account(CpiContext::new_with_signer(
            cpi_program,
            cpi_accounts,
            signer_seeds,
        ))?;

        msg!("TX SUCCESSFULL");

        Ok(())
    }
}
