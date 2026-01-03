use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount};

use crate::state::Amm;
use crate::errors::AmmError;

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(mut)]
    pub amm: Account<'info, Amm>,

    #[account(mut)]
    pub vault_in: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_out: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_in: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_out: Account<'info, TokenAccount>,

    pub user: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Swap>, amount_in: u64, min_out: u64) -> Result<()> {
    require!(amount_in > 0, AmmError::InvalidAmount);

    let x = ctx.accounts.vault_in.amount as u128;
    let y = ctx.accounts.vault_out.amount as u128;

    let fee = (amount_in as u128 * ctx.accounts.amm.fee_bps as u128) / 10_000;
    let amount_in_post_fee = amount_in as u128 - fee;

    let new_x = x + amount_in_post_fee;
    let new_y = (x * y) / new_x;

    let amount_out = y - new_y;
    require!(amount_out >= min_out as u128, AmmError::SlippageExceeded);

    token::transfer(
        ctx.accounts.transfer_in(),
        amount_in,
    )?;

    let seeds = &[
        b"amm",
        ctx.accounts.amm.token_a_mint.as_ref(),
        ctx.accounts.amm.token_b_mint.as_ref(),
        &[ctx.accounts.amm.bump],
    ];

    token::transfer(
        ctx.accounts
            .transfer_out()
            .with_signer(&[seeds]),
        amount_out as u64,
    )?;

    Ok(())
}
