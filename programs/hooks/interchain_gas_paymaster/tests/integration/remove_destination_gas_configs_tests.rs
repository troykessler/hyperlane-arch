use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::remove_destination_gas_configs::ReqRemoveDestinationGasConfigs;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqDestinationGasConfig, ReqGasOracle, ReqSetDestinationGasConfigs};

use crate::common::{create_interchain_gas_paymaster, remove_destination_gas_configs, set_destination_gas_configs, CTX};

/*
 * Test Methods:
 * - remove_single_destination_gas_config
 */

#[test]
fn remove_single_destination_gas_config() {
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

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: configs.clone()
    }, Status::Processed);

    // ACT && ASSERT
    remove_destination_gas_configs(interchain_gas_paymaster_id, ReqRemoveDestinationGasConfigs {
        domain_ids: vec![domain_id_1]
    }, Status::Processed);
}


