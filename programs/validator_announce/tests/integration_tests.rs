use once_cell::sync::Lazy;
use arch_program::bpf_loader::LoaderState;

use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};

use std::fs;
use arch_program::account::AccountMeta;
use arch_program::bitcoin::key::UntweakedKeypair;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::validator_announce_pda_seeds;
use hyperlane_arch_validator_announce::processor::ValidatorAnnounceInstruction;
use hyperlane_arch_validator_announce::state::validator_announce::{ValidatorAnnounceAccount};

pub struct TestContext {
    config: Config,
    client: ArchRpcClient,

    program_pubkey: Pubkey,
    authority_keypair: UntweakedKeypair,
    authority_pubkey: Pubkey,
}

static CTX: Lazy<TestContext> = Lazy::new(|| {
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
            &"../validator_announce/target/sbpf-solana-solana/release/hyperlane_arch_validator_announce.so".to_string(),
        )
        .unwrap();

    let program_account_info = client
        .read_account_info(program_pubkey)
        .expect("read account info should not fail");

    let elf = fs::read("../validator_announce/target/sbpf-solana-solana/release/hyperlane_arch_validator_announce.so")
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

#[test]
fn create_one_validator_announce() {
    // ARRANGE
    let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
    let domain_id = 1234u32;
    let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);
    let (validator_announce_pubkey, validator_announce_bump) = Pubkey::find_program_address(validator_announce_pda_seeds!(validator_announce_id), &CTX.program_pubkey);

    // ACT
    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: domain_id,
    })).unwrap();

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
    println!("{:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Processed);

    // ASSERT
    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
    assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
    assert_eq!(validator_announce_data.local_domain, domain_id);
    assert_eq!(validator_announce_data.bump, validator_announce_bump);
}

#[test]
fn create_multiple_validator_announces() {
    for (i, _) in (0..3).enumerate() {
        // ARRANGE
        let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
        let domain_id = 1234u32 + i as u32;
        let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);
        let (validator_announce_pubkey, validator_announce_bump) = Pubkey::find_program_address(validator_announce_pda_seeds!(validator_announce_id), &CTX.program_pubkey);

        // ACT
        let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(ReqCreate {
            validator_announce_id: Bytes32::from(validator_announce_id),
            mailbox_id: Bytes32::from(mailbox_id),
            local_domain: domain_id,
        })).unwrap();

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
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        // ASSERT
        let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
        let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
        assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
        assert_eq!(validator_announce_data.local_domain, domain_id);
        assert_eq!(validator_announce_data.bump, validator_announce_bump);
    }
}
