use arch_program::account::AccountMeta;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, Status};
use hyperlane_arch_utils::interfaces::{IsmInstruction, ReqIsmVerify};
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage, RawHyperlaneMessage};
use hyperlane_arch_noop_ism::instructions::create::ReqCreate;

use crate::common::{create_noop_ism, CTX};

/*
 * Test Methods:
 * - verify_noop_ism_with_valid_message
 * - verify_noop_ism_with_invalid_message
 */

#[test]
fn verify_noop_ism_with_valid_message() {
    // ARRANGE
    let noop_ism_id = CTX.generate_random_id();

    let noop_ism_pubkey = create_noop_ism(ReqCreate {
        ism_id: noop_ism_id,
    }, Status::Processed);

    let message = HyperlaneMessage::new(
        1,
        1234,
        Bytes32::default(),
        1234,
        Bytes32::default(),
        Bytes32::default().as_ref().to_vec()
    );

    // ACT
    let instruction_data = borsh::to_vec(&IsmInstruction::Verify(ReqIsmVerify {
        message: RawHyperlaneMessage::from(message),
        metadata: vec![]
    })).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(noop_ism_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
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

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("verify {:?}", processed_tx.logs);

    // ASSERT
    assert_eq!(processed_tx.status, Status::Processed);
    // TODO: how to get return data?
}

#[test]
fn verify_noop_ism_with_invalid_message() {
    // ARRANGE
    let noop_ism_id = CTX.generate_random_id();

    let noop_ism_pubkey = create_noop_ism(ReqCreate {
        ism_id: noop_ism_id,
    }, Status::Processed);

    // ACT
    let instruction_data = borsh::to_vec(&IsmInstruction::Verify(ReqIsmVerify {
        message: Bytes32::zero().as_ref().to_vec(),
        metadata: vec![]
    })).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(noop_ism_pubkey, false),
                    AccountMeta::new(CTX.authority_pubkey, true),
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

    let txid = CTX.client.send_transaction(initialize_tx).unwrap();
    let processed_tx = CTX.client.wait_for_processed_transaction(&txid).unwrap();
    println!("verify {:?}", processed_tx.logs);

    // ASSERT
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: Program failed to complete".to_string()));
}