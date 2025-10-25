use arch_program::account::AccountMeta;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_mailbox::instructions::create::ReqCreate;
use hyperlane_arch_mailbox::instructions::dispatch::ReqDispatch;
use hyperlane_arch_mailbox::instructions::set_required_hook::ReqSetRequiredHook;
use hyperlane_arch_mailbox::processor::MailboxInstruction;
use hyperlane_arch_mailbox::state::mailbox::MailboxAccount;
use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate as ReqMerkleTreeHookCreate;
use crate::common::{create_mailbox, create_merkle_tree_hook, set_required_hook, CTX};

/*
 * Test Methods:
 * - dispatch_with_no_hooks_set
 * - dispatch_with_no_default_hook_set
 */

#[test]
fn dispatch_with_no_hooks_set() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let instruction_data = borsh::to_vec(&MailboxInstruction::Dispatch(ReqDispatch {
        destination_domain: domain_id,
        recipient_address: Bytes32::from(CTX.authority_pubkey),
        message_body: Bytes32::default().as_ref().to_vec(),
        hook: None,
        hook_metadata: None,
    })).unwrap();

    let (_, merkle_tree_hook_pubkey, _) = generate_new_keypair(CTX.config.network);
    let (_, merkle_tree_hook_owner_pubkey, _) = generate_new_keypair(CTX.config.network);

    let (_, interchain_gas_paymaster_pubkey, _) = generate_new_keypair(CTX.config.network);
    let (_, interchain_gas_paymaster_owner_pubkey, _) = generate_new_keypair(CTX.config.network);

    let (_, destination_gas_config_pubkey, _) = generate_new_keypair(CTX.config.network);

    // ACT
    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(mailbox_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
                    AccountMeta::new(merkle_tree_hook_pubkey, false),
                    AccountMeta::new(merkle_tree_hook_owner_pubkey, false),
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(interchain_gas_paymaster_owner_pubkey, false),
                    AccountMeta::new(destination_gas_config_pubkey, false),
                ],
                data: instruction_data,
            }],
            Some(CTX.authority_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![CTX.authority_keypair],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("dispatch {:?}", processed_tx.logs);

    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3f0".to_string()));

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.nonce, 0);
    assert_eq!(mailbox_data.latest_dispatched_message, Bytes32::zero());
}

#[test]
fn dispatch_with_no_default_hook_set() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let merkle_tree_hook_id = CTX.generate_random_id();

    let merkle_tree_hook_pubkey = create_merkle_tree_hook(ReqMerkleTreeHookCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id: CTX.program_pubkey,
    }, Status::Processed);

    let _ = set_required_hook(mailbox_id, ReqSetRequiredHook {
        required_hook: merkle_tree_hook_id
    }, Status::Processed);

    let instruction_data = borsh::to_vec(&MailboxInstruction::Dispatch(ReqDispatch {
        destination_domain: domain_id,
        recipient_address: Bytes32::from(CTX.authority_pubkey),
        message_body: Bytes32::default().as_ref().to_vec(),
        hook: None,
        hook_metadata: None,
    })).unwrap();

    let (_, interchain_gas_paymaster_pubkey, _) = generate_new_keypair(CTX.config.network);
    let (_, interchain_gas_paymaster_owner_pubkey, _) = generate_new_keypair(CTX.config.network);

    let (_, destination_gas_config_pubkey, _) = generate_new_keypair(CTX.config.network);

    // ACT
    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(mailbox_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
                    AccountMeta::new(merkle_tree_hook_pubkey, false),
                    AccountMeta::new(CTX.merkle_tree_hook_program_pubkey, false),
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(interchain_gas_paymaster_owner_pubkey, false),
                    AccountMeta::new(destination_gas_config_pubkey, false),
                ],
                data: instruction_data,
            }],
            Some(CTX.authority_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![CTX.authority_keypair],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("dispatch {:?}", processed_tx.logs);

    assert_eq!(processed_tx.status, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.nonce, 1);
    // TODO: assert latest dispatched message is correct and merkle tree in hook
    // assert_eq!(mailbox_data.latest_dispatched_message, Bytes32::zero());
}