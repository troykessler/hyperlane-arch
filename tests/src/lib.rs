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
    use borsh::{BorshDeserialize, BorshSerialize};

    use hyperlane_arch_utils::message::Bytes32;
    use hyperlane_arch_utils::standard_hook::StandardHookMetadata;

    #[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
    pub struct Mailbox {
        /// The id of the mailbox.
        pub mailbox_id: Bytes32,
        /// The local domain.
        pub local_domain: u32,
        /// The nonce of the mailbox.
        pub nonce: u32,

        /// The default ISM.
        pub default_ism: Option<Pubkey>,
        /// The default Hook.
        pub default_hook: Option<Pubkey>,
        /// The required Hook.
        pub required_hook: Option<Pubkey>,

        /// Latest dispatched message, used for auth in hooks
        pub latest_dispatched_message: Bytes32,
        /// Sequence for process, used for better indexing
        pub process_sequence: u32,

        /// The owner of this program, which has privileged permissions.
        pub owner: Option<Pubkey>,
        /// The bump seed of the Mailbox PDA.
        pub bump: u8,
    }

    #[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
    pub struct ReqCreate {
        /// The id of the mailbox
        pub mailbox_id: Bytes32,
        /// The local domain of the Mailbox.
        pub local_domain: u32,
    }

    #[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
    pub struct ReqSetDefaultIsm {
        /// The new default ISM of the Mailbox.
        pub default_ism: Pubkey,
    }

    #[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
    pub struct ReqSetDefaultHook {
        /// The new default hook of the Mailbox.
        pub default_hook: Pubkey,
    }

    #[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
    pub struct ReqSetRequiredHook {
        /// The new required hook of the Mailbox.
        pub required_hook: Pubkey,
    }

    #[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
    pub struct ReqDispatch {
        pub destination_domain: u32,
        pub recipient_address: Bytes32,
        pub message_body: Vec<u8>,
        pub hook: Option<Pubkey>,
        pub hook_metadata: Option<StandardHookMetadata>,
    }

    #[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
    pub enum MailboxInstruction {
        Create(ReqCreate),
        SetDefaultIsm(ReqSetDefaultIsm),
        SetDefaultHook(ReqSetDefaultHook),
        SetRequiredHook(ReqSetRequiredHook),
        Dispatch(ReqDispatch),
    }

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
                &"../program/mailbox/target/sbpf-solana-solana/release/hyperlane_arch.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../program/mailbox/target/sbpf-solana-solana/release/hyperlane_arch.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Program Pubkey: {}", program_pubkey.to_string());

        // --- CREATE ---
        println!("\n--- CREATE ---\n");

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
        let mailbox_data = Mailbox::try_from_slice(&mailbox_info.data).unwrap();
        println!("mailbox_data: {:?}", mailbox_data);
    }
}