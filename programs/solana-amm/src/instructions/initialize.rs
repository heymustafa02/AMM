use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::state::Amm;

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(
        init,
        payer = payer,
        space = Amm::LEN,
        seeds = [b"amm", token_a_mint.key().as_ref(), token_b_mint.key().as_ref()],
        bump
    )]
    pub amm: Account<'info, Amm>,

    pub token_a_mint: Account<'info, Mint>,
    pub token_b_mint: Account<'info, Mint>,

    #[account(
        init,
        payer = payer,
        token::mint = token_a_mint,
        token::authority = amm
    )]
    pub vault_a: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        token::mint = token_b_mint,
        token::authority = amm
    )]
    pub vault_b: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 9,
        mint::authority = amm
    )]
    pub lp_mint: Account<'info, Mint>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<InitializePool>, fee_bps: u16) -> Result<()> {
    let amm = &mut ctx.accounts.amm;

    amm.token_a_mint = ctx.accounts.token_a_mint.key();
    amm.token_b_mint = ctx.accounts.token_b_mint.key();
    amm.vault_a = ctx.accounts.vault_a.key();
    amm.vault_b = ctx.accounts.vault_b.key();
    amm.lp_mint = ctx.accounts.lp_mint.key();
    amm.fee_bps = fee_bps;
    amm.bump = *ctx.bumps.get("amm").unwrap();

    Ok(())
}
