use std::fs;
use arch_program::account::{AccountMeta};
use arch_program::bitcoin::key::UntweakedKeypair;
use arch_program::bpf_loader::LoaderState;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use once_cell::sync::Lazy;
use hyperlane_arch_noop_ism::instructions::create::ReqCreate;
use hyperlane_arch_noop_ism::processor::NoopIsmInstruction;
use hyperlane_arch_noop_ism::state::noop_ism::NoopIsmAccount;

pub struct TestContext {
    pub config: Config,
    pub client: ArchRpcClient,

    pub program_pubkey: Pubkey,
    pub authority_keypair: UntweakedKeypair,
    pub authority_pubkey: Pubkey,
}

impl TestContext {
    pub fn generate_random_id(&self) -> Bytes32 {
        let (_, id, _) = generate_new_keypair(self.config.network);
        Bytes32::from(id)
    }
}

pub static CTX: Lazy<TestContext> = Lazy::new(|| {
    const BPF_LOADER_PATH: &str = "../noop_ism/target/sbpf-solana-solana/release/hyperlane_arch_noop_ism.so";

    let config = Config::localnet();
    let client = ArchRpcClient::new(&config);

    let (program_keypair, _, _) = generate_new_keypair(config.network);

    let (authority_keypair, authority_pubkey, _) = generate_new_keypair(config.network);

    client
        .create_and_fund_account_with_faucet(&authority_keypair)
        .unwrap();

    let deployer = ProgramDeployer::new(&config);

    let program_pubkey = deployer
        .try_deploy_program(
            "Program".to_string(),
            program_keypair,
            authority_keypair,
            &BPF_LOADER_PATH.to_string(),
        )
        .unwrap();

    let program_account_info = client
        .read_account_info(program_pubkey)
        .expect("read account info should not fail");

    let elf = fs::read(BPF_LOADER_PATH)
        .expect("elf path should be available");

    assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

    assert!(program_account_info.is_executable);

    println!("Program Pubkey: {}", program_pubkey.to_string());

    TestContext {
        config,
        client,
        program_pubkey,
        authority_keypair,
        authority_pubkey,
    }
});

pub fn create_noop_ism(req: ReqCreate, assert_status: Status) -> Pubkey {
    let (noop_ism_pubkey, noop_ism_bump) = Pubkey::find_program_address(ism_pda_seeds!(req.ism_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&NoopIsmInstruction::Create(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(noop_ism_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
                ],
                data: instruction_data,
            }],
            Some(CTX.authority_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![CTX.authority_keypair.clone()],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("create {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let noop_ism_info = CTX.client.read_account_info(noop_ism_pubkey).unwrap();
        let noop_ism_data = NoopIsmAccount::fetch(&mut noop_ism_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(noop_ism_data.bump, noop_ism_bump);
    }

    noop_ism_pubkey
}