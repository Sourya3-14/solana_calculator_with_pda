import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calci } from "../target/types/calci";
import { assert, expect } from "chai";
import { Keypair, SystemProgram } from "@solana/web3.js";

describe("calci", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.calci as Program<Calci>;

  // const calciPda = Keypair.generate().publicKey;
  const [calciPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("calci"),
      provider.wallet.publicKey.toBuffer(),
    ],
    program.programId
  );

  it("Is initialized calculator account!", async () => {

    await program.methods.initialize().accounts({
      feePayer: provider.wallet.publicKey,
      // calciAcc: calciPda,
      // systemProgram: SystemProgram.programId,
    }).rpc();

    const account = await program.account.calciResults.fetch(calciPda);

    assert.equal(account.result.toString(), "0");
  });

  it("Adds numbers", async () => {

    await program.methods.add(
      new anchor.BN(10),
      new anchor.BN(8)
    ).accounts({
      calciAcc: calciPda,
    }).rpc();

    const account = await program.account.calciResults.fetch(calciPda);

    assert.equal(account.result.toString(), "18");
  });

  it("Subs numbers", async () => {

    await program.methods.sub(
      new anchor.BN(10),
      new anchor.BN(8)
    ).accounts({
      calciAcc: calciPda,
    }).rpc();

    const account = await program.account.calciResults.fetch(calciPda);

    assert.equal(account.result.toString(), "2");
  });

  it("Divides numbers", async () => {
    try{
    await program.methods.div(
      new anchor.BN(10),
      new anchor.BN(0)
    ).accounts({
      calciAcc: calciPda,
    }).rpc();

    const account = await program.account.calciResults.fetch(calciPda);
    assert.fail("Division by zero should have thrown an error");
  }catch(e){
    const error = e.error.errorMessage;
    expect(error).to.equal("Division by zero not possible");
  }
  });
});