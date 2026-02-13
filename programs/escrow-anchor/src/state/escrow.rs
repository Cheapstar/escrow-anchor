
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub amount:u64,
    pub mint_a:Pubkey,
    pub mint_b:Pubkey,
    pub maker:Pubkey,
    pub bump:u8,
}