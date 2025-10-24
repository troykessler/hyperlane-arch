use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::pay_for_gas::ReqPayForGas;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::{InterchainGasPaymasterAccount};

use crate::common::{claim, create_interchain_gas_paymaster, pay_for_gas, set_destination_gas_configs, CTX};

/*
 * Test Methods:
 * - claim_with_zero_balance_on_the_interchain_gas_paymaster_account
 * - claim_with_balance_on_the_interchain_gas_paymaster_account
 * - claim_with_other_than_beneficiary_account
 */

#[test]
fn claim_with_zero_balance_on_the_interchain_gas_paymaster_account() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (beneficiary_keypair, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&beneficiary_keypair)
        .unwrap();

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    // ACT
    claim(interchain_gas_paymaster_id, beneficiary_keypair, beneficiary_pubkey, Status::Processed);

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 0);
}

#[test]
fn claim_with_balance_on_the_interchain_gas_paymaster_account() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (beneficiary_keypair, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&beneficiary_keypair)
        .unwrap();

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

    pay_for_gas(interchain_gas_paymaster_id, ReqPayForGas {
        message_id: Default::default(),
        destination_domain: domain_id,
        gas_limit: 3,
    }, Status::Processed);

    // ACT
    claim(interchain_gas_paymaster_id, beneficiary_keypair, beneficiary_pubkey, Status::Processed);

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 0);
}

#[test]
fn claim_with_other_than_beneficiary_account() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (beneficiary_keypair, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&beneficiary_keypair)
        .unwrap();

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

    pay_for_gas(interchain_gas_paymaster_id, ReqPayForGas {
        message_id: Default::default(),
        destination_domain: domain_id,
        gas_limit: 3,
    }, Status::Processed);

    let (invalid_beneficiary_keypair, invalid_beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&invalid_beneficiary_keypair)
        .unwrap();

    // ACT
    claim(interchain_gas_paymaster_id, invalid_beneficiary_keypair, invalid_beneficiary_pubkey, Status::Failed("Error processing Instruction 0, error: Program failed to complete".to_string()));

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.balance, 3);
}