/// Running Tests
#[cfg(test)]
mod tests {
    use arch_program::bpf_loader::LoaderState;
    use arch_program::pubkey::Pubkey;

    use arch_sdk::{build_and_sign_transaction, generate_new_keypair, with_secret_key_file, ArchRpcClient, Config, ProgramDeployer, Status};
    use serial_test::serial;

    use std::fs;
    use arch_program::account::AccountMeta;
    use arch_program::sanitized::ArchMessage;

    use hyperlane_arch::mailbox::processor::MailboxInstruction;
    use hyperlane_arch::mailbox::instructions::initialize::ReqInitialize;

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
                &"../program/target/sbpf-solana-solana/release/hyperlane_arch.so".to_string(),
            )
            .unwrap();

        let program_account_info = client
            .read_account_info(program_pubkey)
            .expect("read account info should not fail");

        let elf = fs::read("../program/target/sbpf-solana-solana/release/hyperlane_arch.so")
            .expect("elf path should be available");

        assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

        assert!(program_account_info.is_executable);

        println!("Program Pubkey: {}", program_pubkey.to_string());

        // --- INITIALIZE ---

        let mailbox_pubkey = Pubkey::find_program_address(&[b"mailbox"], &program_pubkey).0;

        println!("Mailbox Pubkey: {}", mailbox_pubkey.to_string());

        let initialize_tx = build_and_sign_transaction(
            ArchMessage::new(
                &[arch_program::instruction::Instruction {
                    program_id: program_pubkey,
                    accounts: vec![
                        AccountMeta::new(mailbox_pubkey, false),
                        AccountMeta::new(authority_pubkey, true),
                        AccountMeta::new(Pubkey::system_program(), false),
                    ],
                    data: borsh::to_vec(&MailboxInstruction::Initialize(
                        ReqInitialize {
                            local_domain: 1234
                        })
                    ).unwrap(),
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
        assert_eq!(processed_tx.status, Status::Processed);

        println!("Created mailbox in transaction: {}", txid.to_string());
    }
}