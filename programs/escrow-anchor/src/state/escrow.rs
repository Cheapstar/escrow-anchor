
use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub amount:u64,
    pub mint:Pubkey,
    pub maker:Pubkey,
    pub bump:u8,
}