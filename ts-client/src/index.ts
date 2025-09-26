import {
  RpcConnection,
  PubkeyUtil,
  ArchConnection, MessageUtil, type SanitizedMessage, type RuntimeTransaction, SignatureUtil,
} from '@saturnbtcio/arch-sdk';
import type { Message, Instruction, Pubkey, CreatedAccount, Arch } from '@saturnbtcio/arch-sdk';
import {CreateMailbox, MailboxInstruction} from "./registry.js";

const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

const PROGRAM_ID = '6a2c5ce62a39b75fe03e8b59c7ce041538f8e18426c7f58f114662656881c7eb'

class ArchSigningSDK {
  private connection: RpcConnection;
  private arch: Arch;
  private account: CreatedAccount;

  private constructor(account: CreatedAccount) {
    this.connection = new RpcConnection('http://localhost:9002');
    this.arch = ArchConnection(this.connection);
    this.account = account;
  }

  public get address(): string {
    return this.account.address;
  }

  public get pubkey(): Pubkey {
    return PubkeyUtil.fromHex(this.account.pubkey);
  }

  public static async fromRandomPrivateKey(): Promise<ArchSigningSDK> {
    const connection = new RpcConnection('http://localhost:9002');
    const arch = ArchConnection(connection);

    const account = await arch.createNewAccount();
    return new ArchSigningSDK(account);
  }

  public async readAccountInfo(): Promise<void> {
    const accountInfo = await this.connection.readAccountInfo(this.pubkey);

    const info = accountInfo as any;
    if (info) {
      console.log('   Address:', this.address);
    }
    if (info.lamports !== undefined) {
      console.log('   Balance:', info.lamports, 'lamports');
    }
    if (info.owner) {
      console.log('   Owner:', Buffer.from(Object.values(info.owner)).toString('hex'));
    }
    if (info.utxo) {
      console.log('   UTXO:', info.utxo);
    }
    if (info.is_executable !== undefined) {
      console.log('   Executable:', info.is_executable);
    }
  }

  public async fundAccount(): Promise<void> {
    await this.connection.createAccountWithFaucet(this.pubkey);
    await this.connection.requestAirdrop(this.pubkey);

    const maxAttempts = 6;

    for (let attempt = 1; attempt <= maxAttempts; attempt++) {
      const waitTime = attempt * 2000; // Increase wait time each attempt
      await wait(waitTime);

      try {
        await this.connection.readAccountInfo(this.pubkey);
        break
      } catch {}
    }
  }

  public async createMailbox({local_domain}: {local_domain: number}): Promise<string> {
    const [mailbox_pubkey] = PubkeyUtil.findProgramAddress([Buffer.from('mailbox')], PubkeyUtil.fromHex(PROGRAM_ID));

    const sanitizedMessage: SanitizedMessage = {
      header: {
        num_required_signatures: 1,
        num_readonly_signed_accounts: 0,
        num_readonly_unsigned_accounts: 0,
      },
      account_keys: [
        mailbox_pubkey,
        this.pubkey, // Signer pubkey
        PubkeyUtil.systemProgram(), // System program
        PubkeyUtil.fromHex(PROGRAM_ID), // Mailbox program
      ],
      recent_blockhash: new Uint8Array(32), // Recent blockhash
      instructions: [
        {
          program_id_index: 3,
          accounts: [0, 1, 2],
          data: new CreateMailbox({
            instruction: MailboxInstruction.Initialize,
            local_domain,
          }).toBuffer(),
        },
      ],
    };

    const transaction: RuntimeTransaction = {
      version: 0,
      signatures: [new Uint8Array(64)], // 64-byte signatures
      message: sanitizedMessage,
    };

    return await this.connection.sendTransaction(transaction);
  }

  public async setDefaultIsm({ism}: {ism: string}): Promise<string> {
    return ''
  }
}

const main = async () => {
  const sdk = await ArchSigningSDK.fromRandomPrivateKey();
  await sdk.fundAccount();
  await sdk.readAccountInfo();

  const txid = await sdk.createMailbox({local_domain: 1234});
  console.log('txid', txid);
};

main()
