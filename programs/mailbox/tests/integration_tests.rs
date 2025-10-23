use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_mailbox::instructions::create::ReqCreate;
use hyperlane_arch_mailbox::state::mailbox::{MailboxAccount};

mod common;
use crate::common::{create_mailbox, CTX};

#[test]
fn create_one_mailbox() {
    // ARRANGE
    let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
    let domain_id = 1337u32;

    // ACT
    let mailbox_pubkey = create_mailbox(ReqCreate {
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: domain_id,
    }, Status::Processed);

    // ASSERT
    let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
    let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(mailbox_data.mailbox_id, Bytes32::from(mailbox_id));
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
    let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);

    let _ = create_mailbox(ReqCreate {
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: 1337u32,
    }, Status::Processed);

    // ACT & ASSERT
    let _ = create_mailbox(ReqCreate {
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: 1338u32,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_mailboxes() {
    for (i, _) in (0..3).enumerate() {
        // ARRANGE
        let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
        let domain_id = 1337u32 + i as u32;

        // ACT
        let mailbox_pubkey = create_mailbox(ReqCreate {
            mailbox_id: Bytes32::from(mailbox_id),
            local_domain: domain_id,
        }, Status::Processed);

        // ASSERT
        let mailbox_info = CTX.client.read_account_info(mailbox_pubkey).unwrap();
        let mailbox_data = MailboxAccount::fetch(&mut mailbox_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(mailbox_data.mailbox_id, Bytes32::from(mailbox_id));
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
