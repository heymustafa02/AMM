use anchor_lang::prelude::*;

#[error_code]
pub enum AmmError {
    #[msg("Invalid amount")]
    InvalidAmount,

    #[msg("Slippage exceeded")]
    SlippageExceeded,

    #[msg("Insufficient liquidity")]
    InsufficientLiquidity,
}
