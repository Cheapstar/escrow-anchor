
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace,Debug)]
pub struct Escrow {
    pub seed:u64,
    pub amount:u64,
    pub mint_a:Pubkey,
    pub mint_b:Pubkey,
    pub maker:Pubkey,
    pub bump:u8,
    pub created_at:i64
}