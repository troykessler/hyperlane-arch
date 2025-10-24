use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::pay_for_gas::ReqPayForGas;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::{InterchainGasPaymasterAccount};

use crate::common::{create_interchain_gas_paymaster, pay_for_gas, set_destination_gas_configs, CTX};

/*
 * Test Methods:
 * - pay_for_gas_with_enough_funds
 * - pay_for_gas_with_not_enough_funds
 * - pay_for_gas_with_invalid_destination_domain
 */

#[test]
fn pay_for_gas_with_enough_funds() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 10_000_000_000u128,
        },
        gas_overhead: 10_000_000_000u128
    };

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    // ACT
    pay_for_gas(interchain_gas_paymaster_id, ReqPayForGas {
        message_id: Default::default(),
        destination_domain: domain_id,
        gas_limit: 3,
    }, Status::Processed);

    // ASSERT
    // TODO: possible to assert how much the authority account paid?

    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 3);
}

#[test]
fn pay_for_gas_with_not_enough_funds() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 10_000_000_000u128,
        },
        gas_overhead: 10_000_000_000u128
    };

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    let balance = CTX.client.read_account_info(CTX.authority_pubkey).unwrap().lamports;

    // ACT
    pay_for_gas(interchain_gas_paymaster_id, ReqPayForGas {
        message_id: Default::default(),
        destination_domain: domain_id,
        gas_limit: (balance + 1) as u128,
    }, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3ed".to_string()));

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 0);
}

#[test]
fn pay_for_gas_with_invalid_destination_domain() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 10_000_000_000u128,
        },
        gas_overhead: 10_000_000_000u128
    };

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    // ACT
    pay_for_gas(interchain_gas_paymaster_id, ReqPayForGas {
        message_id: Default::default(),
        destination_domain: domain_id + 1,
        gas_limit: 3,
    }, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 0);
}