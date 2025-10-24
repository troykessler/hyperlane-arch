use arch_program::account::AccountMeta;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_mailbox::instructions::create::ReqCreate;
use hyperlane_arch_mailbox::instructions::set_required_hook::ReqSetRequiredHook;
use hyperlane_arch_mailbox::processor::MailboxInstruction;
use hyperlane_arch_mailbox::state::mailbox::MailboxAccount;

use crate::common::{create_mailbox, renounce_ownership, set_required_hook, CTX};

/*
 * Test Methods:
 * - set_first_required_hook
 * - overwrite_existing_required_hook
 * - set_required_hook_with_invalid_owner
 * - set_required_hook_on_invalid_mailbox
 * - set_required_hook_with_ownership_renounced
 */

#[test]
fn set_first_required_hook() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let required_hook_id = CTX.generate_random_id();

    // ACT
    set_required_hook(mailbox_id, ReqSetRequiredHook {required_hook: required_hook_id}, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.required_hook, Some(required_hook_id));
}

#[test]
fn overwrite_existing_required_hook() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let required_hook_id = CTX.generate_random_id();

    set_required_hook(mailbox_id, ReqSetRequiredHook {required_hook: required_hook_id}, Status::Processed);

    // ACT
    let new_required_hook_id = CTX.generate_random_id();
    set_required_hook(mailbox_id, ReqSetRequiredHook {required_hook: new_required_hook_id}, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.required_hook, Some(new_required_hook_id));
}

#[test]
fn set_required_hook_with_invalid_owner() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let required_hook_id = CTX.generate_random_id();

    let (invalid_owner_keypair, invalid_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&invalid_owner_keypair)
        .unwrap();

    // ACT
    let instruction_data = borsh::to_vec(&MailboxInstruction::SetRequiredHook(ReqSetRequiredHook {required_hook: required_hook_id})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(mailbox_pubkey, false),
                    AccountMeta::new(invalid_owner_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
                ],
                data: instruction_data,
            }],
            Some(invalid_owner_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![invalid_owner_keypair.clone()],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("set_required_hook {:?}", processed_tx.logs);

    // ASSERT
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));

    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.required_hook, None);
}

#[test]
fn set_required_hook_on_invalid_mailbox() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let required_hook_id = CTX.generate_random_id();

    // ACT & ASSERT
    set_required_hook(
        mailbox_id,
        ReqSetRequiredHook {required_hook: required_hook_id},
        Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string())
    );
}

#[test]
fn set_required_hook_with_ownership_renounced() {
    // ARRANGE
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let required_hook_id = CTX.generate_random_id();

    renounce_ownership(mailbox_id);

    // ACT
    set_required_hook(
        mailbox_id,
        ReqSetRequiredHook {required_hook: required_hook_id},
        Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string())
    );

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.required_hook, None);
}