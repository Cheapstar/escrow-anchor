
use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken,token_interface::{Mint, TokenAccount, TokenInterface,transfer_checked,close_account,CloseAccount,TransferChecked}};
use crate::{error::EscrowError, state::escrow::Escrow};

const FIVE_DAYS:i64 = 5*24*60*60;
// this needs to do 
// 1. taker_ata_b to maker_ata_b
// 2. vault to taker_ata_a 
#[derive(Accounts)]
pub struct Take<'info> {

    #[account(
        mut
    )]
    pub taker:Signer<'info>,
    #[account(mut)]
    pub maker:SystemAccount<'info>,

    pub mint_a:InterfaceAccount<'info,Mint>,

    pub mint_b:InterfaceAccount<'info,Mint>,

    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_a,
        associated_token::authority = taker
    )]
    pub taker_ata_a:Box<InterfaceAccount<'info,TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = taker
    )]
    pub taker_ata_b:Box<InterfaceAccount<'info,TokenAccount>>,


    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_b,
        associated_token::authority = maker
    )]
    pub maker_ata_b:Box<InterfaceAccount<'info,TokenAccount>>,


    #[account(
        mut, 
        seeds = [b"escrow",mint_a.key().as_ref(),mint_b.key().as_ref(),maker.key().as_ref()],
        has_one=mint_a,
        has_one=mint_b,
        has_one=maker,
        close = maker,
        bump
    )]
    pub escrow:Box<Account<'info,Escrow>>,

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


impl<'info> Take<'info> {

    pub fn deposit(&mut self)->Result<()>{
        require!(self.escrow.created_at + FIVE_DAYS < Clock::get()?.unix_timestamp, EscrowError::TooEarlyToTake);


        // 1. taker_ata_b to maker_ata_b
        let cpi_program = self.token_program.to_account_info();
        let taker_to_maker_ctx = CpiContext::new(cpi_program, TransferChecked {
            from:self.taker_ata_b.to_account_info(),
            mint:self.mint_b.to_account_info(),
            to:self.maker_ata_b.to_account_info(),
            authority:self.taker.to_account_info()
        });
        transfer_checked(taker_to_maker_ctx, self.escrow.amount, self.mint_b.decimals)?;
        Ok(())
    }

    pub fn withdraw_and_close_account(&mut self)->Result<()>{
        let bump = self.escrow.bump;
    let amount = self.escrow.amount;  // ← cache this!

let mint_a_key = self.mint_a.key();
let mint_b_key = self.mint_b.key();
let maker_key  = self.maker.key();

let seeds = &[
    b"escrow",
    mint_a_key.as_ref(),
    mint_b_key.as_ref(),
    maker_key.as_ref(),
    &[bump],
];

let signer_seeds = &[&seeds[..]];

        let cpi_program = self.token_program.to_account_info();

        // 2. vault to taker_ata_a
        let vault_to_taker_ctx = CpiContext::new_with_signer(cpi_program, TransferChecked {
            from:self.vault.to_account_info(),
            mint:self.mint_a.to_account_info(),
            to:self.taker_ata_a.to_account_info(),
            authority:self.escrow.to_account_info()
        },signer_seeds);

        transfer_checked(vault_to_taker_ctx, amount, self.mint_a.decimals)?;


        let cpi_program = self.token_program.to_account_info();

        let cpi_accounts = CloseAccount {
            account: self.vault.to_account_info(),
            destination: self.maker.to_account_info(),
            authority: self.escrow.to_account_info(),
        };

        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
        close_account(cpi_context)?;

        msg!("TX SUCCESSFULL");
        Ok(())
    }
}