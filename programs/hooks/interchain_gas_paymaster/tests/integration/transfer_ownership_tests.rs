use arch_program::account::AccountMeta;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_utils::ownership::{OwnershipInstruction, ReqTransferOwnership};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::InterchainGasPaymasterAccount;

use crate::common::{create_interchain_gas_paymaster, renounce_ownership, CTX};

/*
 * Test Methods:
 * - transfer_ownership_to_new_owner
 * - transfer_ownership_from_invalid_owner
 * - transfer_ownership_with_ownership_renounced
 */

#[test]
fn transfer_ownership_to_new_owner() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let (new_owner_keypair, new_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&new_owner_keypair)
        .unwrap();

    // ACT
    let instruction_data = borsh::to_vec(&OwnershipInstruction::TransferOwnership(ReqTransferOwnership {new_owner: new_owner_pubkey})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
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
    println!("transfer_ownership {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Processed);

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.owner, Some(new_owner_pubkey));
}

#[test]
fn transfer_ownership_from_invalid_owner() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let (invalid_owner_keypair, invalid_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&invalid_owner_keypair)
        .unwrap();

    let (new_owner_keypair, new_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&new_owner_keypair)
        .unwrap();

    // ACT
    let instruction_data = borsh::to_vec(&OwnershipInstruction::TransferOwnership(ReqTransferOwnership {new_owner: new_owner_pubkey})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(invalid_owner_pubkey, true),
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
    println!("transfer_ownership {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.owner, Some(CTX.authority_pubkey));
}

#[test]
fn transfer_ownership_with_ownership_renounced() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
       beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let (new_owner_keypair, new_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&new_owner_keypair)
        .unwrap();

    renounce_ownership(interchain_gas_paymaster_id);

    // ACT
    let instruction_data = borsh::to_vec(&OwnershipInstruction::TransferOwnership(ReqTransferOwnership {new_owner: new_owner_pubkey})).unwrap();

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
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
    println!("transfer_ownership {:?}", processed_tx.logs);
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.owner, None);
}
