/// Running Tests
#[cfg(test)]
mod tests {
    use arch_program::bpf_loader::LoaderState;

    use arch_sdk::{build_and_sign_transaction, generate_new_keypair, with_secret_key_file, ArchRpcClient, Config, ProgramDeployer, Status};
    use serial_test::serial;

    use std::fs;
    use arch_program::account::AccountMeta;
    use arch_program::pubkey::Pubkey;
    use arch_program::sanitized::ArchMessage;
    use hyperlane_arch_mailbox::instructions::create::ReqCreate;
    use hyperlane_arch_mailbox::instructions::set_default_hook::ReqSetDefaultHook;
    use hyperlane_arch_mailbox::instructions::set_default_ism::ReqSetDefaultIsm;
    use hyperlane_arch_mailbox::instructions::set_required_hook::ReqSetRequiredHook;
    use hyperlane_arch_mailbox::processor::MailboxInstruction;
    use hyperlane_arch_utils::message::Bytes32;

    #[serial]
    #[test]
    fn test_deploy() {
        let config = Config::localnet();
        let client = ArchRpcClient::new(&config);

        let (program_keypair, _) =
            with_secret_key_file(".program.json").expect("getting caller info should not fail");

        let (authority_keypair, authority_pubkey, _) = generate_new_keypair(config.network);

        client
            .create_and_fund_account_with_faucet(&authority_keypair)
            .unwrap();

        let deployer = ProgramDeployer::new(&config);

        let program_pubkey = deployer
            .try_deploy_program(
                "Hello World Program".to_string(),
                program_keypair,
                authority_keypair,
                &"../mailbox/target/sbpf-solana-solana/release/hyperlane_arch.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../mailbox/target/sbpf-solana-solana/release/hyperlane_arch.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Program Pubkey: {}", program_pubkey.to_string());

        // --- CREATE MAILBOX ---
        println!("\n--- CREATE MAILBOX ---\n");

        let (_, mailbox_id, _) = generate_new_keypair(config.network);
        let (mailbox_pubkey, mailbox_bump) = Pubkey::find_program_address(&["hyperlane-mailbox-".as_bytes(), &mailbox_id.0], &program_pubkey);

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
                    program_id: program_pubkey,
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

        // --- SET DEFAULT ISM ---
        println!("\n--- SET DEFAULT ISM ---\n");

        let (_, default_ism_pubkey, _) = generate_new_keypair(config.network);

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetDefaultIsm(ReqSetDefaultIsm {
            default_ism: default_ism_pubkey,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: program_pubkey,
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

        // --- SET DEFAULT HOOK ---
        println!("\n--- SET DEFAULT HOOK ---\n");

        let (_, default_hook_pubkey, _) = generate_new_keypair(config.network);

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetDefaultHook(ReqSetDefaultHook {
            default_hook: default_hook_pubkey,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: program_pubkey,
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

        // --- SET REQUIRED HOOK ---
        println!("\n--- SET REQUIRED HOOK ---\n");

        let (_, required_hook_pubkey, _) = generate_new_keypair(config.network);

        let instruction_data = borsh::to_vec(&MailboxInstruction::SetRequiredHook(ReqSetRequiredHook {
            required_hook: required_hook_pubkey,
        })).unwrap();

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: program_pubkey,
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

        // --- TEST READ ---
        println!("\n--- TEST READ ---\n");

        let mailbox_info = client.read_account_info(mailbox_pubkey).unwrap();
        println!("mailbox_info data: {:?}", mailbox_info.data);
    }
}