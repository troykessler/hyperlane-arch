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
    use hyperlane_arch_interchain_gas_paymaster::destination_gas_config_pda_seeds;
    use hyperlane_arch_interchain_gas_paymaster::processor::InterchainGasPaymasterInstruction;
    use hyperlane_arch_mailbox::instructions::create::ReqCreate;
    use hyperlane_arch_mailbox::instructions::process::ReqProcess;
    use hyperlane_arch_mailbox::instructions::set_default_hook::ReqSetDefaultHook;
    use hyperlane_arch_mailbox::instructions::set_default_ism::ReqSetDefaultIsm;
    use hyperlane_arch_mailbox::instructions::set_required_hook::ReqSetRequiredHook;
    use hyperlane_arch_mailbox::instructions::dispatch::ReqDispatch;
    use hyperlane_arch_mailbox::instructions::quote_dispatch::ReqQuoteDispatch;
    use hyperlane_arch_mailbox::processor::MailboxInstruction;
    use hyperlane_arch_mailbox::state::mailbox::{MailboxAccount};
    use hyperlane_arch_merkle_tree_hook::processor::MerkleTreeHookInstruction;
    use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate as ReqMerkleTreeHookCreate;
    use hyperlane_arch_noop_ism::processor::NoopIsmInstruction;
    use hyperlane_arch_noop_ism::instructions::create::ReqCreate as ReqNoopIsmCreate;
    use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate as ReqIgpCreate;
    use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};
    use hyperlane_arch_utils::{hook_pda_seeds, ism_pda_seeds};
    use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage, RawHyperlaneMessage};

    #[serial]
    #[test]
    fn test_deploy() {
        let config = Config::localnet();
        let client = ArchRpcClient::new(&config);

        // --- DEPLOY MAILBOX ---
        println!("\n--- DEPLOY MAILBOX ---\n");

        let (mailbox_program_keypair, _, _) = generate_new_keypair(config.network);

        let (authority_keypair, authority_pubkey, _) = generate_new_keypair(config.network);

        client
            .create_and_fund_account_with_faucet(&authority_keypair)
            .unwrap();

        let deployer = ProgramDeployer::new(&config);

        let mailbox_program_pubkey = deployer
            .try_deploy_program(
                "Mailbox Program".to_string(),
                mailbox_program_keypair,
                authority_keypair,
                &"../mailbox/target/sbpf-solana-solana/release/hyperlane_arch_mailbox.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(mailbox_program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../mailbox/target/sbpf-solana-solana/release/hyperlane_arch_mailbox.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Mailbox Program Pubkey: {}", mailbox_program_pubkey.to_string());

        // --- DEPLOY MERKLE TREE HOOK ---
        println!("\n--- DEPLOY MERKLE TREE HOOK ---\n");

        let (merkle_tree_hook_program_keypair, _, _) = generate_new_keypair(config.network);

        let merkle_tree_hook_program_pubkey = deployer
            .try_deploy_program(
                "Merkle Tree Hook Program".to_string(),
                merkle_tree_hook_program_keypair,
                authority_keypair,
                &"../hooks/merkle_tree_hook/target/sbpf-solana-solana/release/hyperlane_arch_merkle_tree_hook.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(merkle_tree_hook_program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../hooks/merkle_tree_hook/target/sbpf-solana-solana/release/hyperlane_arch_merkle_tree_hook.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Merkle Tree Hook Program Pubkey: {}", merkle_tree_hook_program_pubkey.to_string());

        // --- DEPLOY IGP ---
        println!("\n--- DEPLOY IGP ---\n");

        let (igp_program_keypair, _, _) = generate_new_keypair(config.network);

        let igp_program_pubkey = deployer
            .try_deploy_program(
                "Interchain Gas Paymaster Program".to_string(),
                igp_program_keypair,
                authority_keypair,
                &"../hooks/interchain_gas_paymaster/target/sbpf-solana-solana/release/hyperlane_arch_interchain_gas_paymaster.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(igp_program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../hooks/interchain_gas_paymaster/target/sbpf-solana-solana/release/hyperlane_arch_interchain_gas_paymaster.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("IGP Program Pubkey: {}", igp_program_pubkey.to_string());

        // --- DEPLOY NOOP ISM ---
        println!("\n--- DEPLOY NOOP ISM ---\n");

        let (noop_ism_program_keypair, _, _) = generate_new_keypair(config.network);

        let noop_ism_program_pubkey = deployer
            .try_deploy_program(
                "Noop ISM Program".to_string(),
                noop_ism_program_keypair,
                authority_keypair,
                &"../isms/noop_ism/target/sbpf-solana-solana/release/hyperlane_arch_noop_ism.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(noop_ism_program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../isms/noop_ism/target/sbpf-solana-solana/release/hyperlane_arch_noop_ism.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Noop ISM Pubkey: {}", noop_ism_program_pubkey.to_string());

        // --- CREATE MAILBOX ---
        println!("\n--- CREATE MAILBOX ---\n");

        let (_, mailbox_id, _) = generate_new_keypair(config.network);
        let (mailbox_pubkey, mailbox_bump) = Pubkey::find_program_address(&["hyperlane-mailbox-".as_bytes(), &mailbox_id.0], &mailbox_program_pubkey);

        println!("Mailbox ID: {}", mailbox_id);
        println!("Mailbox Pubkey: {}", mailbox_pubkey.to_string());
        println!("Mailbox bump: {}", mailbox_bump);

        let instruction_data = borsh::to_vec(&MailboxInstruction::Create(ReqCreate {
            mailbox_id: Bytes32::from(mailbox_id),
            local_domain: 1234,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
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

        println!("Created mailbox transaction: {}", txid.to_string());

        // --- CREATE NOOP ISM ---
        println!("\n--- CREATE NOOP ISM ---\n");

        let (_, noop_ism_id, _) = generate_new_keypair(config.network);
        let (noop_ism_pubkey, noop_ism_bump) = Pubkey::find_program_address(ism_pda_seeds!(noop_ism_id), &noop_ism_program_pubkey);

        println!("Noop ISM ID: {}", noop_ism_id);
        println!("Noop ISM Pubkey: {}", noop_ism_pubkey.to_string());
        println!("Noop ISM bump: {}", noop_ism_bump);

        let instruction_data = borsh::to_vec(&NoopIsmInstruction::Create(ReqNoopIsmCreate {
            ism_id: Bytes32::from(noop_ism_id),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: noop_ism_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(noop_ism_pubkey, false),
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

        println!("Created noop ism transaction: {}", txid.to_string());

        // --- SET DEFAULT ISM ---
        println!("\n--- SET DEFAULT ISM ---\n");

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetDefaultIsm(ReqSetDefaultIsm {
            default_ism: Bytes32::from(noop_ism_id),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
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

        println!("Created set default ism transaction: {}", txid.to_string());

        // --- CREATE MERKLE TREE HOOK ---
        println!("\n--- CREATE MERKLE TREE HOOK ---\n");

        let (_, merkle_tree_hook_id, _) = generate_new_keypair(config.network);
        let (merkle_tree_hook_pubkey, merkle_tree_hook_bump) = Pubkey::find_program_address(hook_pda_seeds!(merkle_tree_hook_id), &merkle_tree_hook_program_pubkey);

        println!("Merkle Tree Hook ID: {}", merkle_tree_hook_id);
        println!("Merkle Tree Hook Pubkey: {}", merkle_tree_hook_pubkey.to_string());
        println!("Merkle Tree Hook bump: {}", merkle_tree_hook_bump);

        let instruction_data = borsh::to_vec(&MerkleTreeHookInstruction::Create(ReqMerkleTreeHookCreate {
            merkle_tree_hook_id: Bytes32::from(merkle_tree_hook_id),
            parent: mailbox_program_pubkey,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: merkle_tree_hook_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(merkle_tree_hook_pubkey, false),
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

        println!("Created merkle tree hook transaction: {}", txid.to_string());

        // --- SET REQUIRED HOOK ---
        println!("\n--- SET REQUIRED HOOK ---\n");

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetRequiredHook(ReqSetRequiredHook {
            required_hook: Bytes32::from(merkle_tree_hook_id),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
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

        println!("Created set required hook transaction: {}", txid.to_string());

        // --- CREATE IGP ---
        println!("\n--- CREATE IGP ---\n");

        let (_, igp_id, _) = generate_new_keypair(config.network);
        let (igp_pubkey, igp_bump) = Pubkey::find_program_address(hook_pda_seeds!(igp_id), &igp_program_pubkey);

        println!("IGP ID: {}", igp_id);
        println!("IGP Pubkey: {}", igp_pubkey.to_string());
        println!("IGP bump: {}", igp_bump);

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::Create(ReqIgpCreate {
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

        // --- SET DESTINATION GAS CONFIG ---
        println!("\n--- SET DESTINATION GAS CONFIG ---\n");

        let (config_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(igp_id, 4321u32.to_le_bytes()), &igp_program_pubkey);

        println!("Destination Gas Config: {}", config_pubkey);

        let c = ReqDestinationGasConfig {
            gas_oracle: ReqGasOracle {
                token_exchange_rate: 1,
                gas_price: 1
            },
            gas_overhead: 10_000_000_000u128,
        };

        let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetDestinationGasConfigs(ReqSetDestinationGasConfigs {
            configs: vec![(4321u32, c)]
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

        // --- SET DEFAULT HOOK ---
        println!("\n--- SET DEFAULT HOOK ---\n");

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetDefaultHook(ReqSetDefaultHook {
            default_hook: Bytes32::from(igp_id),
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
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

        println!("Created set default hook transaction: {}", txid.to_string());

        // --- TEST READ ---
        println!("\n--- TEST READ ---\n");

        let mailbox_info = client.read_account_info(mailbox_pubkey).unwrap();
        let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap();
        println!("mailbox_data: {:?}", mailbox_data);

        // --- DISPATCH ---
        println!("\n--- DISPATCH ---\n");

        let instruction_data = borsh::to_vec(&MailboxInstruction::Dispatch(ReqDispatch {
            destination_domain: 4321,
            recipient_address: Bytes32::from(authority_pubkey),
            message_body: Bytes32::default().as_ref().to_vec(),
            hook: None,
            hook_metadata: None,
        })).unwrap();

        let mth = client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let igp = client.read_account_info(igp_pubkey).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                        AccountMeta::new(merkle_tree_hook_pubkey, false),
                        AccountMeta::new(mth.owner, false),
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(igp.owner, false),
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

        println!("Created dispatch transaction: {}", txid.to_string());

        // --- PROCESS ---
        println!("\n--- PROCESS ---\n");

        let message = HyperlaneMessage::new(
            1,
            4321,
            Bytes32::default(),
            1234,
            Bytes32::default(),
            Bytes32::default().as_ref().to_vec()
        );

        let (processed_message_pubkey, processed_message_bump) = Pubkey::find_program_address(&["hyperlane-processed-message-".as_bytes(), message.id().as_ref()], &mailbox_program_pubkey);

        println!("Processed Message ID: {:x?}", message.id());
        println!("Processed Message Pubkey: {}", processed_message_pubkey.to_string());
        println!("Processed Message bump: {}", processed_message_bump);

        let instruction_data = borsh::to_vec(&MailboxInstruction::Process(ReqProcess {
            metadata: Bytes32::default().as_ref().to_vec(),
            raw_message: RawHyperlaneMessage::from(message),
        })).unwrap();

        // steps for dynamically calling ISM contract
        // fetch the defaultIsm which is the seed for the ISM pda pubkey
        // fetch the ism program address from ism pda pubkey owner
        // submit the accounts with the tx

        let nism = client.read_account_info(noop_ism_pubkey).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(processed_message_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                        AccountMeta::new(noop_ism_pubkey, false),
                        AccountMeta::new(nism.owner, false),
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

        println!("Created process transaction: {}", txid.to_string());

        // --- QUOTE DISPATCH ---
        println!("\n--- QUOTE DISPATCH ---\n");

        let instruction_data = borsh::to_vec(&MailboxInstruction::QuoteDispatch(ReqQuoteDispatch {
            destination_domain: 4321,
            recipient_address: Bytes32::from(authority_pubkey),
            message_body: Bytes32::default().as_ref().to_vec(),
            hook: None,
            hook_metadata: None,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: mailbox_program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(merkle_tree_hook_pubkey, false),
                        AccountMeta::new(mth.owner, false),
                        AccountMeta::new(igp_pubkey, false),
                        AccountMeta::new(igp.owner, false),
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