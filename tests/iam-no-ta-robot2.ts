import * as anchor from "@project-serum/anchor";
import { Program } from "@project-serum/anchor";
import { IamNoTaRobot2 } from "../target/types/iam_no_ta_robot2";

describe("iam-no-ta-robot2", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.IamNoTaRobot2 as Program<IamNoTaRobot2>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });
});
