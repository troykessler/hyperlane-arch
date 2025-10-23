use arch_program::account::AccountMeta;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_mailbox::instructions::create::ReqCreate;
use hyperlane_arch_mailbox::instructions::set_default_ism::ReqSetDefaultIsm;
use hyperlane_arch_mailbox::processor::MailboxInstruction;
use hyperlane_arch_mailbox::state::mailbox::{MailboxAccount};

mod common;
use crate::common::{create_mailbox, generate_random_id, set_default_ism, CTX};

#[test]
fn create_one_mailbox() {
    // ARRANGE
    let mailbox_id = generate_random_id();
    let domain_id = 1337u32;

    // ACT
    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.mailbox_id, mailbox_id);
    assert_eq!(mailbox_data.local_domain, domain_id);
    assert_eq!(mailbox_data.nonce, 0);

    assert_eq!(mailbox_data.default_ism, None);
    assert_eq!(mailbox_data.default_hook, None);
    assert_eq!(mailbox_data.required_hook, None);

    assert_eq!(mailbox_data.latest_dispatched_message, Bytes32::zero());
    assert_eq!(mailbox_data.process_sequence, 0);

    assert_eq!(mailbox_data.owner, Some(CTX.authority_pubkey));
}

#[test]
fn create_one_mailbox_with_same_id() {
    // ARRANGE
    let mailbox_id = generate_random_id();

    let _ = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: 1337u32,
    }, Status::Processed);

    // ACT & ASSERT
    let _ = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: 1338u32,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_mailboxes() {
    for (i, _) in (0..3).enumerate() {
        // ARRANGE
        let mailbox_id = generate_random_id();
        let domain_id = 1337u32 + i as u32;

        // ACT
        let mailbox_pubkey = create_mailbox(ReqCreate {
            mailbox_id,
            local_domain: domain_id,
        }, Status::Processed);

        // ASSERT
        let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
        let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(mailbox_data.mailbox_id, mailbox_id);
        assert_eq!(mailbox_data.local_domain, domain_id);
        assert_eq!(mailbox_data.nonce, 0);

        assert_eq!(mailbox_data.default_ism, None);
        assert_eq!(mailbox_data.default_hook, None);
        assert_eq!(mailbox_data.required_hook, None);

        assert_eq!(mailbox_data.latest_dispatched_message, Bytes32::zero());
        assert_eq!(mailbox_data.process_sequence, 0);

        assert_eq!(mailbox_data.owner, Some(CTX.authority_pubkey));
    }
}

#[test]
fn set_first_default_ism() {
    // ARRANGE
    let mailbox_id = generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let default_ism_id = generate_random_id();

    // ACT
    set_default_ism(mailbox_id, ReqSetDefaultIsm {default_ism: default_ism_id}, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.default_ism, Some(default_ism_id));
}

#[test]
fn overwrite_existing_default_ism() {
    // ARRANGE
    let mailbox_id = generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let default_ism_id = generate_random_id();

    set_default_ism(mailbox_id, ReqSetDefaultIsm {default_ism: default_ism_id}, Status::Processed);

    // ACT
    let new_default_ism_id = generate_random_id();
    set_default_ism(mailbox_id, ReqSetDefaultIsm {default_ism: new_default_ism_id}, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.default_ism, Some(new_default_ism_id));
}

#[test]
fn set_default_ism_with_invalid_owner() {
    // ARRANGE
    let mailbox_id = generate_random_id();
    let domain_id = 1337u32;

    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    let default_ism_id = generate_random_id();

    let (invalid_owner_keypair, invalid_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&invalid_owner_keypair)
        .unwrap();

    // ACT
    let instruction_data = borsh::to_vec(&MailboxInstruction::SetDefaultIsm(ReqSetDefaultIsm {default_ism: default_ism_id})).unwrap();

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
    println!("set_default_ism {:?}", processed_tx.logs);

    // ASSERT
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));
}

#[test]
fn set_default_ism_on_invalid_mailbox() {
    // ARRANGE
    let mailbox_id = generate_random_id();
    let default_ism_id = generate_random_id();

    // ACT & ASSERT
    set_default_ism(
        mailbox_id, 
        ReqSetDefaultIsm {default_ism: default_ism_id},
        Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string())
    );
}
