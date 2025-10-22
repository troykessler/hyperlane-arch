use std::fs;
use arch_program::account::{AccountMeta};
use arch_program::bitcoin::key::UntweakedKeypair;
use arch_program::bpf_loader::LoaderState;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};
use hyperlane_arch_utils::eth::{hash_concat, EthAddress};
use hyperlane_arch_utils::message::Bytes32;
use once_cell::sync::Lazy;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::processor::ValidatorAnnounceInstruction;
use hyperlane_arch_validator_announce::state::validator_announce::{ValidatorAnnounceAccount};
use hyperlane_arch_validator_announce::{announcement_pda_seeds, validator_announce_pda_seeds, validator_storage_locations_pda_seeds};
use hyperlane_arch_validator_announce::instructions::announce::ReqAnnounce;
use hyperlane_arch_validator_announce::state::validator_storage_locations::ValidatorStorageLocationsAccount;

pub struct TestContext {
    pub config: Config,
    pub client: ArchRpcClient,

    pub program_pubkey: Pubkey,
    pub authority_keypair: UntweakedKeypair,
    pub authority_pubkey: Pubkey,
}

pub static CTX: Lazy<TestContext> = Lazy::new(|| {
    const BPF_LOADER_PATH: &str = "../validator_announce/target/sbpf-solana-solana/release/hyperlane_arch_validator_announce.so";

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

pub fn create_validator_announce(req: ReqCreate) -> Pubkey {
    let (validator_announce_pubkey, validator_announce_bump) = Pubkey::find_program_address(validator_announce_pda_seeds!(req.validator_announce_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(validator_announce_pubkey, false),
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
    assert_eq!(processed_tx.status, Status::Processed);

    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(validator_announce_data.bump, validator_announce_bump);

    validator_announce_pubkey
}

pub fn announce_first_validator() -> (Pubkey, Pubkey) {
    let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let validator_announce_pubkey = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    });

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location".to_string();

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    let announcement_id = hash_concat(&address, &storage_location);

    let (announcement_pubkey, _) = Pubkey::find_program_address(announcement_pda_seeds!(announcement_id), &CTX.program_pubkey);
    let (validator_storage_locations_pubkey, validator_storage_locations_bump) = Pubkey::find_program_address(validator_storage_locations_pda_seeds!(validator_announce_id, address), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Announce(ReqAnnounce {
        validator_announce_id: Bytes32::from(validator_announce_id),
        address,
        storage_location,
        signature,
    })).unwrap();

    let tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(validator_announce_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(announcement_pubkey, false),
                    AccountMeta::new(validator_storage_locations_pubkey, false),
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

    let txid = CTX.client.send_transaction(tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("announce: {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Processed);

    let validator_announce_info = CTX.client.read_account_info(validator_storage_locations_pubkey).unwrap();
    let validator_announce_data = ValidatorStorageLocationsAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(validator_announce_data.bump, validator_storage_locations_bump);

    (validator_announce_pubkey, validator_storage_locations_pubkey)
}
