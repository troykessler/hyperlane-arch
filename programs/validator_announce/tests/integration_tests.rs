use arch_program::account::AccountMeta;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_utils::eth::{announcement_digest, hash_concat, EthAddress};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_validator_announce::instructions::announce::ReqAnnounce;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::processor::ValidatorAnnounceInstruction;
use hyperlane_arch_validator_announce::state::validator_announce::{ValidatorAnnounceAccount};
use hyperlane_arch_validator_announce::{announcement_pda_seeds, validator_storage_locations_pda_seeds};

mod common;
use crate::common::{create_validator_announce_with_calldata, CTX};

#[test]
fn create_one_validator_announce() {
    // ARRANGE
    let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);
    let (_, mailbox_id, _) = generate_new_keypair(CTX.config.network);
    let domain_id = 1337u32;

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
        let domain_id = 1337u32 + i as u32;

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

#[test]
fn announce_new_validator_with_valid_signature() {
    // ARRANGE
    let (_, validator_announce_id, _) = generate_new_keypair(CTX.config.network);

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Create(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    })).unwrap();

    let validator_announce_pubkey = create_validator_announce_with_calldata(validator_announce_id, instruction_data);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location".to_string();

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    let announcement_id = hash_concat(&address, &storage_location);

    let (announcement_pubkey, _) = Pubkey::find_program_address(announcement_pda_seeds!(announcement_id), &CTX.program_pubkey);
    let (validator_storage_locations_pubkey, _) = Pubkey::find_program_address(validator_storage_locations_pda_seeds!(validator_announce_id, address), &CTX.program_pubkey);

    // ACT
    let instruction_data = borsh::to_vec(&ValidatorAnnounceInstruction::Announce(ReqAnnounce {
        validator_announce_id: Bytes32::from(validator_announce_id),
        address,
        storage_location,
        signature,
    })).unwrap();

    let tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(validator_announce_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
                    AccountMeta::new(announcement_pubkey, false),
                    AccountMeta::new(validator_storage_locations_pubkey, false),
                    AccountMeta::new(Pubkey::system_program(), false),
                ],
                data: instruction_data,
            }],
            Some(CTX.authority_pubkey),
            CTX.client.get_best_finalized_block_hash().unwrap()
        ),
        vec![CTX.authority_keypair.clone()],
        CTX.config.network,
    )
        .expect("Failed to build and sign transaction");

    let txid = CTX.client.send_transaction(tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("announce: {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Processed);
}
