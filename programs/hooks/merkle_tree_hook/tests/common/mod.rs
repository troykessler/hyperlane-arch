use std::fs;
use arch_program::account::{AccountMeta};
use arch_program::bitcoin::key::UntweakedKeypair;
use arch_program::bpf_loader::LoaderState;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};
use hyperlane_arch_utils::message::Bytes32;
use once_cell::sync::Lazy;
use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate;
use hyperlane_arch_merkle_tree_hook::processor::MerkleTreeHookInstruction;
use hyperlane_arch_merkle_tree_hook::state::merkle_tree_hook::MerkleTreeHookAccount;
use hyperlane_arch_utils::{hook_pda_seeds, mailbox_pda_seeds};
use hyperlane_arch_utils::interfaces::{HookInstruction, ReqPostDispatch, ReqQuoteDispatch};

pub fn hex_str_to_bytes32(hex_string: &str) -> Bytes32 {
    hex::decode(hex_string).unwrap().as_slice().into()
}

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
    const BPF_LOADER_PATH: &str = "../../target/sbpf-solana-solana/release/hyperlane_arch_merkle_tree_hook.so";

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

pub fn create_merkle_tree_hook(req: ReqCreate, assert_status: Status) -> Pubkey {
    let (merkle_tree_hook_pubkey, merkle_tree_hook_bump) = Pubkey::find_program_address(hook_pda_seeds!(req.merkle_tree_hook_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&MerkleTreeHookInstruction::Create(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(merkle_tree_hook_pubkey, false),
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
        let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(merkle_tree_hook_data.bump, merkle_tree_hook_bump);
    }

    merkle_tree_hook_pubkey
}

pub fn post_dispatch(hook_id: Bytes32, req: ReqPostDispatch, assert_status: Status) -> Pubkey {
    let (merkle_tree_hook_pubkey, merkle_tree_hook_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
    let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();
    
    let (mailbox_pubkey, _) = Pubkey::find_program_address(mailbox_pda_seeds!(merkle_tree_hook_data.mailbox_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&HookInstruction::PostDispatch(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(merkle_tree_hook_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(mailbox_pubkey, false),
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
    println!("post_dispatch {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(merkle_tree_hook_data.bump, merkle_tree_hook_bump);
    }

    merkle_tree_hook_pubkey
}

pub fn quote_dispatch(hook_id: Bytes32, req: ReqQuoteDispatch, assert_status: Status) -> Pubkey {
    let (merkle_tree_hook_pubkey, merkle_tree_hook_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&HookInstruction::QuoteDispatch(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![],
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
    println!("quote_dispatch {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(merkle_tree_hook_data.bump, merkle_tree_hook_bump);
    }

    merkle_tree_hook_pubkey
}
