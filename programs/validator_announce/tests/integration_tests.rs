use arch_sdk::{generate_new_keypair};

use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::processor::ValidatorAnnounceInstruction;
use hyperlane_arch_validator_announce::state::validator_announce::{ValidatorAnnounceAccount};

mod common;
use crate::common::{create_validator_announce_with_calldata, CTX};

#[test]
fn create_one_validator_announce() {
    // ARRANGE
    let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);
    let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
    let domain_id = 1234u32;

    // ACT
    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id: Bytes32::from(mailbox_id),
        local_domain: domain_id,
    })).unwrap();

    let validator_announce_pubkey = create_validator_announce_with_calldata(validator_announce_id, instruction_data);

    // ASSERT
    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
    assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
    assert_eq!(validator_announce_data.local_domain, domain_id);
}

#[test]
fn create_multiple_validator_announces() {
    for (i, _) in (0..3).enumerate() {
        // ARRANGE
        let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);
        let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
        let domain_id = 1234u32 + i as u32;

        // ACT
        let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(ReqCreate {
            validator_announce_id: Bytes32::from(validator_announce_id),
            mailbox_id: Bytes32::from(mailbox_id),
            local_domain: domain_id,
        })).unwrap();

        let validator_announce_pubkey = create_validator_announce_with_calldata(validator_announce_id, instruction_data);

        // ASSERT
        let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
        let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(validator_announce_data.validator_announce_id, Bytes32::from(validator_announce_id));
        assert_eq!(validator_announce_data.mailbox_id, Bytes32::from(mailbox_id));
        assert_eq!(validator_announce_data.local_domain, domain_id);
    }
}
