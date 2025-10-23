/// Running Tests
#[cfg(test)]
mod tests {
    use arch_program::bpf_loader::LoaderState;

    use arch_sdk::{build_and_sign_transaction, generate_new_keypair, ArchRpcClient, Config, ProgramDeployer, Status};
    use serial_test::serial;

    use std::fs;
    use arch_program::account::AccountMeta;
    use arch_program::pubkey::Pubkey;
    use arch_program::sanitized::ArchMessage;
    use hyperlane_arch_utils::hook_pda_seeds;
    use hyperlane_arch_utils::interfaces::{HookInstruction, ReqPostDispatch, ReqQuoteDispatch};
    use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
    use hyperlane_arch_utils::metadata::StandardHookMetadata;
    use hyperlane_arch_interchain_gas_paymaster::destination_gas_config_pda_seeds;
    use hyperlane_arch_interchain_gas_paymaster::instructions::claim::ReqClaim;
    use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
    use hyperlane_arch_interchain_gas_paymaster::instructions::pay_for_gas::ReqPayForGas;
    use hyperlane_arch_interchain_gas_paymaster::instructions::set_beneficiary::ReqSetBeneficiary;
    use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};
    use hyperlane_arch_interchain_gas_paymaster::processor::InterchainGasPaymasterInstruction;

    #[serial]
    #[test]
    fn test_deploy() {
        let config = Config::localnet();
        let client = ArchRpcClient::new(&config);

        // --- DEPLOY IGP ---
        println!("\n--- DEPLOY IGP ---\n");

        let (igp_program_keypair, _, _) = generate_new_keypair(config.network);

        let (authority_keypair, authority_pubkey, _) = generate_new_keypair(config.network);

        client
            .create_and_fund_account_with_faucet(&authority_keypair)
            .unwrap();

        let deployer = ProgramDeployer::new(&config);

        let igp_program_pubkey = deployer
            .try_deploy_program(
                "Interchain Gas Paymaster Program".to_string(),
                igp_program_keypair,
                authority_keypair,
                &"../../target/sbpf-solana-solana/release/hyperlane_arch_interchain_gas_paymaster.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(igp_program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../../target/sbpf-solana-solana/release/hyperlane_arch_interchain_gas_paymaster.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("IGP Program Pubkey: {}", igp_program_pubkey.to_string());

        // --- CREATE IGP ---
        println!("\n--- CREATE IGP ---\n");

        let (_, igp_id, _) = generate_new_keypair(config.network);
        let (igp_pubkey, igp_bump) = Pubkey::find_program_address(hook_pda_seeds!(igp_id), &igp_program_pubkey);

        println!("IGP ID: {}", igp_id);
        println!("IGP Pubkey: {}", igp_pubkey.to_string());
        println!("IGP bump: {}", igp_bump);

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::Create(ReqCreate {
            hook_id: Bytes32::from(igp_id),
            beneficiary: authority_pubkey
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created igp transaction: {}", txid.to_string());

        // --- SET BENEFICIARY ---
        println!("\n--- SET BENEFICIARY ---\n");

        let (beneficiary_keypair, beneficiary_pubkey, _) = generate_new_keypair(config.network);

        println!("Beneficiary: {}", beneficiary_pubkey);

        client
            .create_and_fund_account_with_faucet(&beneficiary_keypair)
            .unwrap();

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetBeneficiary(ReqSetBeneficiary {
            beneficiary: beneficiary_pubkey
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(beneficiary_pubkey, false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created set beneficiary transaction: {}", txid.to_string());

        // --- SET DESTINATION GAS CONFIG ---
        println!("\n--- SET DESTINATION GAS CONFIG ---\n");

        let domain_id = 1234u32;

        let (config_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(igp_id, domain_id.to_le_bytes()), &igp_program_pubkey);

        let c = ReqDestinationGasConfig {
            gas_oracle: ReqGasOracle {
                token_exchange_rate: 1,
                gas_price: 1
            },
            gas_overhead: 10_000_000_000u128,
        };

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetDestinationGasConfigs(ReqSetDestinationGasConfigs {
            configs: vec![(domain_id, c)]
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                        AccountMeta::new(config_pubkey, false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created set destination gas configs transaction: {}", txid.to_string());

        // --- PAY FOR GAS ---
        println!("\n--- PAY FOR GAS ---\n");

        let message = HyperlaneMessage::new(
            1,
            1234,
            Bytes32::default(),
            1234,
            Bytes32::default(),
            Bytes32::default().as_ref().to_vec()
        );

        let (config_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(igp_id, message.destination.to_le_bytes()), &igp_program_pubkey);

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::PayForGas(ReqPayForGas {
            message_id: message.id(),
            destination_domain: message.destination,
            gas_limit: 10_000_000_000u128,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                        AccountMeta::new(config_pubkey, false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created pay for gas transaction: {}", txid.to_string());

        // --- CLAIM ---
        println!("\n--- CLAIM ---\n");

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::Claim(ReqClaim {})).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(beneficiary_pubkey, true),
                    ],
                    data: instruction_data,
                }],
                Some(beneficiary_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![beneficiary_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created claim transaction: {}", txid.to_string());

        // --- POST DISPATCH ---
        println!("\n--- POST DISPATCH ---\n");

        let message = HyperlaneMessage::new(
            1,
            1234,
            Bytes32::default(),
            1234,
            Bytes32::default(),
            Bytes32::default().as_ref().to_vec()
        );

        let (config_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(igp_id, message.destination.to_le_bytes()), &igp_program_pubkey);

        let instruction_data = borsh::to_vec(&HookInstruction::PostDispatch(ReqPostDispatch {
            message: message.clone(),
            metadata: Some(StandardHookMetadata {
                gas_limit: 10_000_000_000u128,
                custom_bytes: None
            }),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                        AccountMeta::new(config_pubkey, false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created post dispatch transaction: {}", txid.to_string());

        // --- QUOTE DISPATCH ---
        println!("\n--- QUOTE DISPATCH ---\n");

        let message = HyperlaneMessage::new(
            1,
            1234,
            Bytes32::default(),
            1234,
            Bytes32::default(),
            Bytes32::default().as_ref().to_vec()
        );

        let (config_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(igp_id, message.destination.to_le_bytes()), &igp_program_pubkey);

        let instruction_data = borsh::to_vec(&HookInstruction::QuoteDispatch(ReqQuoteDispatch {
            message: message.clone(),
            metadata: Some(StandardHookMetadata {
                gas_limit: 10_000_000_000u128,
                custom_bytes: None
            }),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: igp_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(config_pubkey, false),
                    ],
                    data: instruction_data,
                }],
                Some(authority_pubkey),
                client.get_best_finalized_block_hash().unwrap()
            ),
            vec![authority_keypair],
            config.network,
        )
            .expect("Failed to build and sign transaction");

        let txid = client.send_transaction(initialize_tx).unwrap();
        let processed_tx = client.wait_for_processed_transaction(&txid).unwrap();
        println!("{:?}", processed_tx.logs);
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created quote dispatch transaction: {}", txid.to_string());
    }
}