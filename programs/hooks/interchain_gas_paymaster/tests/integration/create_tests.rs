use std::collections::BTreeMap;
use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::{InterchainGasPaymasterAccount};
use hyperlane_arch_utils::types::HookTypes;

use crate::common::{create_interchain_gas_paymaster, CTX};

/*
 * Test Methods:
 * - create_one_interchain_gas_paymaster
 * - create_one_interchain_gas_paymaster_with_same_id
 * - create_multiple_interchain_gas_paymasters
 */

#[test]
fn create_one_interchain_gas_paymaster() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    // ACT
    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.hook_id, interchain_gas_paymaster_id);

    assert_eq!(interchain_gas_paymaster_data.beneficiary, beneficiary_pubkey);
    assert_eq!(interchain_gas_paymaster_data.hook_type, HookTypes::INTERCHAINGASPAYMASTER);
    assert_eq!(interchain_gas_paymaster_data.balance, 0u64);

    assert_eq!(interchain_gas_paymaster_data.destination_gas_configs, BTreeMap::new());

    assert_eq!(interchain_gas_paymaster_data.owner, Some(CTX.authority_pubkey));
}

#[test]
fn create_one_interchain_gas_paymaster_with_same_id() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    // ACT & ASSERT
    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_interchain_gas_paymasters() {
    for _ in 0..3 {
        // ARRANGE
        let interchain_gas_paymaster_id = CTX.generate_random_id();
        let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

        // ACT
        let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
            hook_id: interchain_gas_paymaster_id,
            beneficiary: beneficiary_pubkey,
        }, Status::Processed);

        // ASSERT
        let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
        let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(interchain_gas_paymaster_data.hook_id, interchain_gas_paymaster_id);

        assert_eq!(interchain_gas_paymaster_data.beneficiary, beneficiary_pubkey);
        assert_eq!(interchain_gas_paymaster_data.hook_type, HookTypes::INTERCHAINGASPAYMASTER);
        assert_eq!(interchain_gas_paymaster_data.balance, 0u64);

        assert_eq!(interchain_gas_paymaster_data.destination_gas_configs, BTreeMap::new());

        assert_eq!(interchain_gas_paymaster_data.owner, Some(CTX.authority_pubkey));
    }
}