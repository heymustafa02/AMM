import { createMint, getOrCreateAssociatedTokenAccount, mintTo } from "@solana/spl-token";
import * as anchor from "@coral-xyz/anchor";

export async function createTokenMint(provider, authority) {
  return createMint(
    provider.connection,
    authority,
    authority.publicKey,
    null,
    9
  );
}

export async function mintTokens(
  provider,
  mint,
  destination,
  authority,
  amount
) {
  return mintTo(
    provider.connection,
    authority,
    mint,
    destination,
    authority,
    amount
  );
}
