import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaAmm } from "../target/types/solana_amm";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
} from "@solana/spl-token";
import { assert } from "chai";

describe("solana-amm", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SolanaAmm as Program<SolanaAmm>;
  const user = provider.wallet;

  let mintA: anchor.web3.PublicKey;
  let mintB: anchor.web3.PublicKey;

  let userA: any;
  let userB: any;
  let userLP: any;

  let ammPda: anchor.web3.PublicKey;
  let vaultA: anchor.web3.PublicKey;
  let vaultB: anchor.web3.PublicKey;
  let lpMint: anchor.web3.PublicKey;

  it("Creates mints", async () => {
    mintA = await createMint(
      provider.connection,
      user.payer,
      user.publicKey,
      null,
      9
    );

    mintB = await createMint(
      provider.connection,
      user.payer,
      user.publicKey,
      null,
      9
    );

    userA = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      user.payer,
      mintA,
      user.publicKey
    );

    userB = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      user.payer,
      mintB,
      user.publicKey
    );

    await mintTo(
      provider.connection,
      user.payer,
      mintA,
      userA.address,
      user.payer,
      1_000_000_000
    );

    await mintTo(
      provider.connection,
      user.payer,
      mintB,
      userB.address,
      user.payer,
      1_000_000_000
    );
  });
