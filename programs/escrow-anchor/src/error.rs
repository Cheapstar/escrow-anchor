use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("CCannot Take Escrow before 5 days")]
    TooEarlyToTake,
}