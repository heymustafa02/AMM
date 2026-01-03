use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::state::Amm;
use crate::errors::AmmError;

#[derive(Accounts)]
pub struct AddLiquidity<'info> {
    #[account(mut, has_one = vault_a, has_one = vault_b)]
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

pub fn handler(ctx: Context<AddLiquidity>, amount_a: u64, amount_b: u64) -> Result<()> {
    require!(amount_a > 0 && amount_b > 0, AmmError::InvalidAmount);

    token::transfer(
        ctx.accounts
            .transfer_to_vault_a()
            .with_signer(&[]),
        amount_a,
    )?;

    token::transfer(
        ctx.accounts
            .transfer_to_vault_b()
            .with_signer(&[]),
        amount_b,
    )?;

    let lp_to_mint = amount_a.min(amount_b);

    let seeds = &[
        b"amm",
        ctx.accounts.amm.token_a_mint.as_ref(),
        ctx.accounts.amm.token_b_mint.as_ref(),
        &[ctx.accounts.amm.bump],
    ];

    token::mint_to(
        ctx.accounts
            .mint_lp()
            .with_signer(&[seeds]),
        lp_to_mint,
    )?;

    Ok(())
}
