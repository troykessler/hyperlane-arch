use arch_program::pubkey::Pubkey;
use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::destination_gas_config_pda_seeds;
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};
use hyperlane_arch_interchain_gas_paymaster::state::destination_gas_config::DestinationGasConfigAccount;
use crate::common::{create_interchain_gas_paymaster, set_destination_gas_configs, CTX};

#[test]
fn set_first_destination_gas_config() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    // ACT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    // ASSERT
    let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(interchain_gas_paymaster_id, domain_id.to_le_bytes()), &CTX.program_pubkey);

    let destination_gas_configs_info = CTX.client.read_account_info(destination_gas_configs_pubkey).unwrap();
    let destination_gas_configs_data = DestinationGasConfigAccount::fetch(&mut destination_gas_configs_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(destination_gas_configs_data.hook_id, interchain_gas_paymaster_id);
    assert_eq!(destination_gas_configs_data.domain_id, domain_id);
    assert_eq!(destination_gas_configs_data.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
    assert_eq!(destination_gas_configs_data.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
    assert_eq!(destination_gas_configs_data.gas_overhead, destination_gas_config.gas_overhead);
}

#[test]
fn set_first_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id_1 = 1234u32;
    let destination_gas_config_1 = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    let domain_id_2 = 1235u32;
    let destination_gas_config_2 = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    let configs = vec![(domain_id_1, destination_gas_config_1.clone()), (domain_id_2, destination_gas_config_2.clone())];

    // ACT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: configs.clone()
    }, Status::Processed);

    // ASSERT
    for (domain_id, destination_gas_config) in configs {
        let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(interchain_gas_paymaster_id, domain_id.to_le_bytes()), &CTX.program_pubkey);

        let destination_gas_configs_info = CTX.client.read_account_info(destination_gas_configs_pubkey).unwrap();
        let destination_gas_configs_data = DestinationGasConfigAccount::fetch(&mut destination_gas_configs_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(destination_gas_configs_data.hook_id, interchain_gas_paymaster_id);
        assert_eq!(destination_gas_configs_data.domain_id, domain_id);
        assert_eq!(destination_gas_configs_data.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
        assert_eq!(destination_gas_configs_data.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
        assert_eq!(destination_gas_configs_data.gas_overhead, destination_gas_config.gas_overhead);
    }
}

#[test]
fn set_existing_and_new_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    let domain_id_1 = 1234u32;
    let destination_gas_config_1 = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 2,
            gas_price: 2,
        },
        gas_overhead: 20_000_000_000u128
    };

    let domain_id_2 = 1235u32;
    let destination_gas_config_2 = ReqDestinationGasConfig {
        gas_oracle: ReqGasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    let configs = vec![(domain_id_1, destination_gas_config_1.clone()), (domain_id_2, destination_gas_config_2.clone())];

    // ACT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: configs.clone()
    }, Status::Processed);

    // ASSERT
    for (domain_id, destination_gas_config) in configs {
        let (destination_gas_configs_pubkey, _) = Pubkey::find_program_address(destination_gas_config_pda_seeds!(interchain_gas_paymaster_id, domain_id.to_le_bytes()), &CTX.program_pubkey);

        let destination_gas_configs_info = CTX.client.read_account_info(destination_gas_configs_pubkey).unwrap();
        let destination_gas_configs_data = DestinationGasConfigAccount::fetch(&mut destination_gas_configs_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(destination_gas_configs_data.hook_id, interchain_gas_paymaster_id);
        assert_eq!(destination_gas_configs_data.domain_id, domain_id);
        assert_eq!(destination_gas_configs_data.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
        assert_eq!(destination_gas_configs_data.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
        assert_eq!(destination_gas_configs_data.gas_overhead, destination_gas_config.gas_overhead);
    }
}