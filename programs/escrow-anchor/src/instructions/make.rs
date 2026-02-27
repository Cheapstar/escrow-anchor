use crate::state::escrow::Escrow;
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

// this is doing maker_ata_a to vault
#[derive(Accounts)]
pub struct Make<'info> {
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
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [b"escrow",mint_a.key().as_ref(),mint_b.key().as_ref(),maker.key().as_ref()],
        bump
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_a,
        associated_token::authority = escrow
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> Make<'info> {
    // So basically in this instruction we will transfer token from maker_ata to escrow_ata
    pub fn initialize(&mut self, amount: u64, seed: u64, bumps: &MakeBumps) -> Result<()> {
        let clock = Clock::get()?;
        self.escrow.set_inner(Escrow {
            seed: seed,
            amount: amount,
            mint_a: self.mint_a.key(),
            mint_b: self.mint_b.key(),
            maker: *self.maker.key,
            bump: bumps.escrow,
            created_at: clock.unix_timestamp,
        });
        Ok(())
    }

    pub fn transfer(&mut self, amount: u64) -> Result<()> {
        let transfer_acc = TransferChecked {
            from: self.maker_ata_a.to_account_info(),
            mint: self.mint_a.to_account_info(),
            to: self.vault.to_account_info(),
            authority: self.maker.to_account_info(),
        };

        let cpi_program = self.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, transfer_acc);
        transfer_checked(cpi_ctx, amount, self.mint_a.decimals);

        msg!("TX SUCCESSFULL");

        Ok(())
    }
}
