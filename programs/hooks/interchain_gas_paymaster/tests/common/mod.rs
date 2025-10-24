use std::fs;
use arch_program::account::{AccountMeta};
use arch_program::bitcoin::key::UntweakedKeypair;
use arch_program::bpf_loader::LoaderState;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};
use hyperlane_arch_utils::message::Bytes32;
use once_cell::sync::Lazy;
use hyperlane_arch_interchain_gas_paymaster::destination_gas_config_pda_seeds;
use hyperlane_arch_interchain_gas_paymaster::instructions::claim::ReqClaim;
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::pay_for_gas::ReqPayForGas;
use hyperlane_arch_interchain_gas_paymaster::instructions::remove_destination_gas_configs::ReqRemoveDestinationGasConfigs;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_beneficiary::ReqSetBeneficiary;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::ReqSetDestinationGasConfigs;
use hyperlane_arch_interchain_gas_paymaster::processor::InterchainGasPaymasterInstruction;
use hyperlane_arch_interchain_gas_paymaster::state::destination_gas_config::DestinationGasConfigAccount;
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::InterchainGasPaymasterAccount;
use hyperlane_arch_utils::hook_pda_seeds;
use hyperlane_arch_utils::ownership::{OwnershipInstruction, ReqRenounceOwnership};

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
    const BPF_LOADER_PATH: &str = "../../target/sbpf-solana-solana/release/hyperlane_arch_interchain_gas_paymaster.so";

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

pub fn renounce_ownership(interchain_gas_paymaster_id: Bytes32) {
    let (interchain_gas_paymaster_pubkey, _) = Pubkey::find_program_address(hook_pda_seeds!(interchain_gas_paymaster_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&OwnershipInstruction::RenounceOwnership(ReqRenounceOwnership {})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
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
    println!("renounce ownership {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Processed);

    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.owner, None);
}

pub fn create_interchain_gas_paymaster(req: ReqCreate, assert_status: Status) -> Pubkey {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(req.hook_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::Create(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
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
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);
    }

    interchain_gas_paymaster_pubkey
}

pub fn set_beneficiary(hook_id: Bytes32, req: ReqSetBeneficiary, assert_status: Status) {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetBeneficiary(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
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
    println!("set_beneficiary {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);
    }
}

pub fn set_destination_gas_configs(hook_id: Bytes32, req: ReqSetDestinationGasConfigs, assert_status: Status) {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let accounts = &mut vec![
        AccountMeta::new(interchain_gas_paymaster_pubkey, false),
        AccountMeta::new(CTX.authority_pubkey, true),
        AccountMeta::new(Pubkey::system_program(), false),
    ];

    for (domain_id, _) in req.configs.clone() {
        let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(hook_id, domain_id.to_le_bytes()), &CTX.program_pubkey);
        accounts.push(AccountMeta::new(destination_gas_configs_pubkey, false))
    }

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetDestinationGasConfigs(ReqSetDestinationGasConfigs {configs: req.configs.clone()})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: accounts.to_vec(),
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
    println!("set_destination_gas_configs {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);

        for (domain_id, _) in req.configs.clone() {
            let (destination_gas_configs_pubkey, destination_gas_configs_bump) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(hook_id, domain_id.to_le_bytes()), &CTX.program_pubkey);

            let destination_gas_configs_info = CTX.client.read_account_info(destination_gas_configs_pubkey).unwrap();
            let destination_gas_configs_data = DestinationGasConfigAccount::fetch(&mut destination_gas_configs_info.data.as_slice()).unwrap().into_inner();

            assert_eq!(destination_gas_configs_data.bump, destination_gas_configs_bump);
        }
    }
}

pub fn remove_destination_gas_configs(hook_id: Bytes32, req: ReqRemoveDestinationGasConfigs, assert_status: Status) {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let accounts = &mut vec![
        AccountMeta::new(interchain_gas_paymaster_pubkey, false),
        AccountMeta::new(CTX.authority_pubkey, true),
        AccountMeta::new(Pubkey::system_program(), false),
    ];

    for domain_id in req.domain_ids.clone() {
        let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(hook_id, domain_id.to_le_bytes()), &CTX.program_pubkey);
        accounts.push(AccountMeta::new(destination_gas_configs_pubkey, false))
    }

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::RemoveDestinationGasConfigs(ReqRemoveDestinationGasConfigs {domain_ids: req.domain_ids.clone()})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: accounts.to_vec(),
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
    println!("remove_destination_gas_configs {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);

        for domain_id in req.domain_ids.clone() {
            let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(hook_id, domain_id.to_le_bytes()), &CTX.program_pubkey);

            assert_eq!(CTX.client.read_account_info(destination_gas_configs_pubkey).unwrap().lamports, 0);
        }
    }
}

pub fn pay_for_gas(hook_id: Bytes32, req: ReqPayForGas, assert_status: Status) {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);
    let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(hook_id, req.destination_domain.to_le_bytes()), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::PayForGas(req)).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
                    AccountMeta::new(destination_gas_configs_pubkey, false),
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
    println!("pay_for_gas {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);
    }
}

pub fn claim(hook_id: Bytes32, beneficiary_keypair: UntweakedKeypair, beneficiary_pubkey: Pubkey, assert_status: Status) {
    let (interchain_gas_paymaster_pubkey, interchain_gas_paymaster_bump) = Pubkey::find_program_address(hook_pda_seeds!(hook_id), &CTX.program_pubkey);

    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::Claim(ReqClaim {})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(beneficiary_pubkey, true),
                ],
                data: instruction_data,
            }],
            Some(beneficiary_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![beneficiary_keypair.clone()],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("claim {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, assert_status);

    if assert_status == Status::Processed {
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.bump, interchain_gas_paymaster_bump);
    }
}