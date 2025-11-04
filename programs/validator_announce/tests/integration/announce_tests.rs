use arch_program::hashing_functions::keccak256;
use arch_sdk::{Status};
use secp256k1::{Message, PublicKey, Secp256k1, SecretKey};
use hyperlane_arch_utils::eth::{announcement_digest, EthAddress};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_validator_announce::instructions::announce::ReqAnnounce;
use hyperlane_arch_validator_announce::instructions::create::ReqCreate;
use hyperlane_arch_validator_announce::state::validator_announce::ValidatorAnnounceAccount;
use crate::common::{announce_validator, create_validator_announce, CTX};

/*
 * Test Methods:
 * - announce_new_validator_with_valid_signature
 * - announce_new_validator_twice_with_same_storage_location
 * - announce_new_validator_twice_with_new_storage_location
 * - announce_new_validator_with_invalid_address
 * - announce_new_validator_with_invalid_storage_location
 * - announce_new_validator_with_invalid_signature
 */

#[test]
fn announce_new_validator_with_valid_signature() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    // ACT
    let (validator_announce_pubkey, validator_storage_locations_pubkey) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature,
    }, Status::Processed);

    // ASSERT
    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    let validator_storage_locations_info = CTX.client.read_account_info(validator_storage_locations_pubkey).unwrap();
    println!("{:?}", validator_storage_locations_info.data.as_slice());
    // let validator_storage_locations_data = ValidatorStorageLocationsAccount::fetch(&mut validator_storage_locations_info.data.as_slice()).unwrap().into_inner();
    //
    // assert_eq!(validator_storage_locations_data.validator_announce_id, validator_announce_data.validator_announce_id);
    // assert_eq!(validator_storage_locations_data.validator_address, address);
    // assert_eq!(validator_storage_locations_data.storage_locations.len(), 1);
    // assert_eq!(validator_storage_locations_data.storage_locations[0], storage_location);
}

#[test]
fn announce_new_validator_twice_with_same_storage_location() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature: signature.clone(),
    }, Status::Processed);

    // ACT & ASSERT
    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature: signature.clone(),
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn announce_new_validator_twice_with_new_storage_location() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature: signature.clone(),
    }, Status::Processed);

    // new storage location
    let storage_location = "s3://test-storage-location-2";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0xf99cb033863c301735d2718cbf38b75781fa5d82d6fef4f356807676ec8e6eba

    // cast wallet sign 0xf99cb033863c301735d2718cbf38b75781fa5d82d6fef4f356807676ec8e6eba --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x61ba5463eb0eef489ba67675bf002afaffc1bb35eb65359ea3c7fc9f3b91a98802241ffb25b50704a345db9fcba1bddc82af29a95895f5e53d14c0fe8a8cc4e71c
    let signature = hex::decode("61ba5463eb0eef489ba67675bf002afaffc1bb35eb65359ea3c7fc9f3b91a98802241ffb25b50704a345db9fcba1bddc82af29a95895f5e53d14c0fe8a8cc4e71c").unwrap();

    // ACT
    let (validator_announce_pubkey, validator_storage_locations_pubkey) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature: signature.clone(),
    }, Status::Processed);

    // ASSERT
    let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
    let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

    let validator_storage_locations_info = CTX.client.read_account_info(validator_storage_locations_pubkey).unwrap();
    // let validator_storage_locations_data = ValidatorStorageLocationsAccount::fetch(&mut validator_storage_locations_info.data.as_slice()).unwrap().into_inner();
    //
    // assert_eq!(validator_storage_locations_data.validator_announce_id, validator_announce_data.validator_announce_id);
    // assert_eq!(validator_storage_locations_data.validator_address, address);
    // assert_eq!(validator_storage_locations_data.storage_locations.len(), 2);
    // assert_eq!(validator_storage_locations_data.storage_locations[1], storage_location);
}

#[test]
fn announce_new_validator_with_invalid_address() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    // take new wallet address here to trigger error
    let address_bytes: [u8; 20] = hex::decode("f763E7c400dd848b451A1e7bC67f589889bb5Aa9")
        .unwrap()
        .try_into()
        .unwrap();
    let invalid_address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    // ACT & ASSERT
    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address: invalid_address,
        storage_location: storage_location.to_string(),
        signature,
    }, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3f0".to_string()));
}

#[test]
fn announce_new_validator_with_invalid_storage_location() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let invalid_storage_location = "s3://test-storage-location-invalid";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    let signature = hex::decode("467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c").unwrap();

    // ACT & ASSERT
    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: invalid_storage_location.to_string(),
        signature,
    }, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3f0".to_string()));
}

#[test]
fn announce_new_validator_with_invalid_signature() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    // For creating the test signatures cast was used: https://getfoundry.sh/cast/overview

    // Address:     0x62E01F8dE359b19544D2283BA964275079D84229
    // Private key: 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4

    let address_bytes: [u8; 20] = hex::decode("62E01F8dE359b19544D2283BA964275079D84229")
        .unwrap()
        .try_into()
        .unwrap();
    let address = EthAddress::from(address_bytes);
    let storage_location = "s3://test-storage-location-invalid";

    // let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
    // println!("announcement digest: 0x{}", hex::encode(announcement_digest));
    // -> 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357

    // cast wallet sign 0x701e8531845644dec9fe9d98cab46d2a798b5d688499942253ae624cc6639357 --private-key 0xf9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4 --no-hash
    // -> 0x467f73ba318b457ffd5f3326df881e486a51b4a63b5eb7d0360fab391bceb5806064c72710827c284df2bfada8e6947c7eb371b06331e595b15261a3bfaa4a3a1c
    // but take different invalid signature here
    let invalid_signature = hex::decode("116e02ff4e34fcd65b6f90de611b238d0aac083533a2daad2c36b9f05d3bbfd775283174a4cca0cab5dff0dbcd3b0548c0554171f53a6662b70f656d306701f01b").unwrap();

    // ACT & ASSERT
    let (_, _) = announce_validator(validator_announce_id, ReqAnnounce {
        address,
        storage_location: storage_location.to_string(),
        signature: invalid_signature,
    }, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3f0".to_string()));
}

#[test]
fn announce_many_storage_locations() {
    // ARRANGE
    let validator_announce_id = CTX.generate_random_id();

    // we hardcode the mailbox and domain id here to have the same announcement digest for every test run
    let mailbox_id = Bytes32::from(hex::decode("3aa17cd8507688d009e9169b2b7837ea67d345937c96ab7eaa083004ee559122").unwrap().as_slice());
    let domain_id = 1337u32;

    let _ = create_validator_announce(ReqCreate {
        validator_announce_id: Bytes32::from(validator_announce_id),
        mailbox_id,
        local_domain: domain_id,
    }, Status::Processed);

    for i in 0..100 {
        let secp = Secp256k1::new();
        let secret_key = SecretKey::from_slice(hex::decode("f9543fd89448ca678be87e46bb576fff01494e85ce29e5e8f9ea0d43da2612a4").unwrap().as_slice()).unwrap();

        let public_key = PublicKey::from_secret_key(&secp, &secret_key);
        let pubkey_serialized = public_key.serialize_uncompressed();

        let address = EthAddress::from(keccak256(&pubkey_serialized[1..]));

        // 128 byte storage location
        let storage_location = format!("s3://this-is-a-very-long-storage-location-test-string-to-test-if-the-program-can-handle-this-without-running-out-of-heap-memory-since-this-was-a-big-issue-before-and-this-test-verifies-if-the-new-implementation-can-handle-this-correctly-{}", i);

        let announcement_digest = announcement_digest(&storage_location, domain_id, mailbox_id);
        let message = Message::from_slice(announcement_digest.0.as_slice()).unwrap();

        let signature = secp.sign_ecdsa_recoverable(&message, &secret_key);
        let (rec_id, sig_bytes) = signature.serialize_compact();

        let mut signature_65 = [0u8; 65];
        signature_65[..64].copy_from_slice(&sig_bytes[..]);
        signature_65[64] = rec_id.to_i32() as u8;

        // ACT
        let (validator_announce_pubkey, validator_storage_locations_pubkey) = announce_validator(validator_announce_id, ReqAnnounce {
            address,
            storage_location: storage_location.to_string(),
            signature: signature_65.to_vec(),
        }, Status::Processed);

        // ASSERT
        let validator_announce_info = CTX.client.read_account_info(validator_announce_pubkey).unwrap();
        let validator_announce_data = ValidatorAnnounceAccount::fetch(&mut validator_announce_info.data.as_slice()).unwrap().into_inner();

        let validator_storage_locations_info = CTX.client.read_account_info(validator_storage_locations_pubkey).unwrap();
        let storage_locations_length = u32::from_le_bytes(validator_storage_locations_info.data[96..100].try_into().unwrap());
        println!("storage locations length: {}", storage_locations_length);
        // let validator_storage_locations_data = ValidatorStorageLocationsAccount::fetch(&mut validator_storage_locations_info.data.as_slice()).unwrap().into_inner();
        //
        // assert_eq!(validator_storage_locations_data.validator_announce_id, validator_announce_data.validator_announce_id);
        // assert_eq!(validator_storage_locations_data.validator_address, address);
        // assert_eq!(validator_storage_locations_data.storage_locations.len(), i+1);
    }
}