use arch_program::account::AccountMeta;
use arch_program::pubkey::Pubkey;
use arch_program::sanitized::ArchMessage;
use arch_sdk::{build_and_sign_transaction, generate_new_keypair, Status};
use hyperlane_arch_interchain_gas_paymaster::instructions::create::ReqCreate;
use hyperlane_arch_interchain_gas_paymaster::instructions::set_destination_gas_configs::{ReqSetDestinationGasConfigs};
use hyperlane_arch_interchain_gas_paymaster::processor::InterchainGasPaymasterInstruction;
use hyperlane_arch_interchain_gas_paymaster::state::interchain_gas_paymaster::{DestinationGasConfig, GasOracle, InterchainGasPaymasterAccount};
use hyperlane_arch_utils::hook_pda_seeds;

use crate::common::{create_interchain_gas_paymaster, renounce_ownership, set_destination_gas_configs, CTX};

/*
 * Test Methods:
 * - set_first_destination_gas_config
 * - set_first_destination_gas_configs
 * - set_existing_and_new_destination_gas_configs
 * - set_empty_destination_gas_configs
 * - set_destination_gas_configs_with_invalid_owner
 * - set_destination_gas_configs_on_invalid_interchain_gas_paymaster
 * - set_destination_gas_configs_with_ownership_renounced
 * - set_100_destination_gas_configs
 */

#[test]
fn set_first_destination_gas_config() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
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
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();
    
    assert!(interchain_gas_paymaster_data.destination_gas_configs.contains_key(&domain_id));
    let config = interchain_gas_paymaster_data.destination_gas_configs.get(&domain_id).unwrap();

    assert_eq!(config.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
    assert_eq!(config.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
    assert_eq!(config.gas_overhead, destination_gas_config.gas_overhead);
}

#[test]
fn set_first_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id_1 = 1234u32;
    let destination_gas_config_1 = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    let domain_id_2 = 1235u32;
    let destination_gas_config_2 = DestinationGasConfig {
        gas_oracle: GasOracle {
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
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    for (domain_id, destination_gas_config) in configs {
        assert!(interchain_gas_paymaster_data.destination_gas_configs.contains_key(&domain_id));
        let config = interchain_gas_paymaster_data.destination_gas_configs.get(&domain_id).unwrap();

        assert_eq!(config.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
        assert_eq!(config.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
        assert_eq!(config.gas_overhead, destination_gas_config.gas_overhead);
    }
}

#[test]
fn set_existing_and_new_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Processed);

    let domain_id_1 = 1234u32;
    let destination_gas_config_1 = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 2,
            gas_price: 2,
        },
        gas_overhead: 20_000_000_000u128
    };

    let domain_id_2 = 1235u32;
    let destination_gas_config_2 = DestinationGasConfig {
        gas_oracle: GasOracle {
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
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    for (domain_id, destination_gas_config) in configs {
        assert!(interchain_gas_paymaster_data.destination_gas_configs.contains_key(&domain_id));
        let config = interchain_gas_paymaster_data.destination_gas_configs.get(&domain_id).unwrap();

        assert_eq!(config.gas_oracle.gas_price, destination_gas_config.gas_oracle.gas_price);
        assert_eq!(config.gas_oracle.token_exchange_rate, destination_gas_config.gas_oracle.token_exchange_rate);
        assert_eq!(config.gas_overhead, destination_gas_config.gas_overhead);
    }
}

#[test]
fn set_empty_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    // ACT && ASSERT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![]
    }, Status::Processed);
}

#[test]
fn set_destination_gas_configs_with_invalid_owner() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    let (invalid_owner_keypair, invalid_owner_pubkey, _) = generate_new_keypair(CTX.config.network);
    CTX.client
        .create_and_fund_account_with_faucet(&invalid_owner_keypair)
        .unwrap();

    // ACT
    let instruction_data = borsh::to_vec(&InterchainGasPaymasterInstruction::SetDestinationGasConfigs(ReqSetDestinationGasConfigs {configs: vec![(domain_id, destination_gas_config)]})).unwrap();

    let (interchain_gas_paymaster_pubkey, _) = Pubkey::find_program_address(hook_pda_seeds!(interchain_gas_paymaster_id), &CTX.program_pubkey);

    let initialize_tx = build_and_sign_transaction(
        ArchMessage::new(
            &[arch_program::instruction::Instruction {
                program_id: CTX.program_pubkey,
                accounts: vec![
                    AccountMeta::new(interchain_gas_paymaster_pubkey, false),
                    AccountMeta::new(invalid_owner_pubkey, true),
                    AccountMeta::new(Pubkey::system_program(), false),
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
    println!("set_destination_gas_configs {:?}", processed_tx.logs);

    // ASSERT
    assert_eq!(processed_tx.status, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));
}

#[test]
fn set_destination_gas_configs_on_invalid_interchain_gas_paymaster() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    // ACT & ASSERT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));
}

#[test]
fn set_destination_gas_configs_with_ownership_renounced() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let _ = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    renounce_ownership(interchain_gas_paymaster_id);

    // ACT & ASSERT
    set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
        configs: vec![(domain_id, destination_gas_config.clone())]
    }, Status::Failed("Error processing Instruction 0, error: invalid program argument".to_string()));
}

#[test]
fn set_100_destination_gas_configs() {
    // ARRANGE
    let interchain_gas_paymaster_id = CTX.generate_random_id();
    let (_, beneficiary_pubkey, _) = generate_new_keypair(CTX.config.network);

    let interchain_gas_paymaster_pubkey = create_interchain_gas_paymaster(ReqCreate {
        hook_id: interchain_gas_paymaster_id,
        beneficiary: beneficiary_pubkey,
    }, Status::Processed);

    let domain_id = 1234u32;
    let destination_gas_config = DestinationGasConfig {
        gas_oracle: GasOracle {
            token_exchange_rate: 1,
            gas_price: 1,
        },
        gas_overhead: 10_000_000_000u128
    };

    // ACT
    for i in 0..200 {
        let mut configs = vec![];

        for d in 0..10 {
            configs.push((domain_id+((10*i) + d), destination_gas_config.clone()));
        }

        set_destination_gas_configs(interchain_gas_paymaster_id, ReqSetDestinationGasConfigs {
            configs
        }, Status::Processed);
    }

    // ASSERT
    let interchain_gas_paymaster_info = CTX.client.read_account_info(interchain_gas_paymaster_pubkey).unwrap();
    let interchain_gas_paymaster_data = InterchainGasPaymasterAccount::fetch(&mut interchain_gas_paymaster_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(interchain_gas_paymaster_data.destination_gas_configs.len(), 200);
}
