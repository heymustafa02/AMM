use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::state::Amm;
use crate::errors::AmmError;

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    #[account(
        mut,
        has_one = vault_a,
        has_one = vault_b,
        has_one = lp_mint
    )]
    pub amm: Account<'info, Amm>,

    #[account(mut)]
    pub vault_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(mut)]
    pub lp_mint: Account<'info, Mint>,

    #[account(mut)]
    pub user_a: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_b: Account<'info, TokenAccount>,
    #[account(mut)]
    pub user_lp: Account<'info, TokenAccount>,

    pub user: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<RemoveLiquidity>, lp_amount: u64) -> Result<()> {
    require!(lp_amount > 0, AmmError::InvalidAmount);

    let total_lp = ctx.accounts.lp_mint.supply;
    require!(total_lp > 0, AmmError::InsufficientLiquidity);

    let vault_a_balance = ctx.accounts.vault_a.amount;
    let vault_b_balance = ctx.accounts.vault_b.amount;

    let amount_a = (lp_amount as u128)
        .checked_mul(vault_a_balance as u128)
        .unwrap()
        .checked_div(total_lp as u128)
        .unwrap() as u64;

    let amount_b = (lp_amount as u128)
        .checked_mul(vault_b_balance as u128)
        .unwrap()
        .checked_div(total_lp as u128)
        .unwrap() as u64;

    // Burn LP tokens
    token::burn(
        ctx.accounts.burn_lp(),
        lp_amount,
    )?;

    let seeds = &[
        b"amm",
        ctx.accounts.amm.token_a_mint.as_ref(),
        ctx.accounts.amm.token_b_mint.as_ref(),
        &[ctx.accounts.amm.bump],
    ];

    // Transfer Token A
    token::transfer(
        ctx.accounts
            .transfer_a_to_user()
            .with_signer(&[seeds]),
        amount_a,
    )?;

    // Transfer Token B
    token::transfer(
        ctx.accounts
            .transfer_b_to_user()
            .with_signer(&[seeds]),
        amount_b,
    )?;

    Ok(())
}
