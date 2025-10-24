use arch_sdk::{Status};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::state::validator_announce::ValidatorAnnounceAccount;

use crate::common::{create_validator_announce, CTX};

/*
 * Test Methods:
 * - create_one_validator_announce
 * - create_one_validator_announce_with_same_id
 * - create_multiple_validator_announces
 */

#[test]
fn create_one_validator_announce() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let domain_id = 1337u32;

    // ACT
    let validator_announce_pubkey = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: domain_id,
    }, Status::Processed);

    // ASSERT
    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
    assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
    assert_eq!(validator_announce_data.local_domain, domain_id);
}

#[test]
fn create_one_validator_announce_with_same_id() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: 1337u32,
    }, Status::Processed);

    let mailbox_id = CTX.generate_random_id();

    // ACT & ASSERT
    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: 1338u32,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_validator_announces() {
    for (i, _) in (0..3).enumerate() {
        // ARRANGE
        let validator_announce_id = CTX.generate_random_id();
        let mailbox_id = CTX.generate_random_id();
        let domain_id = 1337u32 + i as u32;

        // ACT
        let validator_announce_pubkey = create_validator_announce(ReqCreate {
            validator_announce_id: Bytes32::from(validator_announce_id),
            mailbox_id: Bytes32::from(mailbox_id),
            local_domain: domain_id,
        }, Status::Processed);

        // ASSERT
        let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
        let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
        assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
        assert_eq!(validator_announce_data.local_domain, domain_id);
    }
}