use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::ownership::{AccessControl};
use crate::destination_gas_config_pda_seeds;
use crate::state::destination_gas_config::{DestinationGasConfig, DestinationGasConfigAccount, GasOracle};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ReqGasOracle {
    pub token_exchange_rate: u128,
    pub gas_price: u128,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ReqDestinationGasConfig {
    pub gas_oracle: ReqGasOracle,
    pub gas_overhead: u128,
}

/// Instruction data for the set destination gas configs instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetDestinationGasConfigs {
    /// The destination gas configs to set in the igp
    pub configs: Vec<(u32, ReqDestinationGasConfig)>,
}

/// Sets the destination gas configs of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The system program account.
/// 3-n. The destination gas config accounts.
pub fn set_destination_gas_configs(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqSetDestinationGasConfigs,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    interchain_gas_paymaster.ensure_owner_signer(owner_info)?;

    // Account 2: System account.
    let system_program_info = next_account_info(account_iter)?;

    for (domain_id, config) in req.configs {
        let destination_gas_config_info = next_account_info(account_iter)?;

        let (destination_gas_config_key, destination_gas_config_bump) =
            Pubkey::find_program_address(destination_gas_config_pda_seeds!(interchain_gas_paymaster.hook_id, domain_id.to_le_bytes()), program_id);

        assert!(destination_gas_config_info.key.eq(&destination_gas_config_key));

        if is_pda_account_initialized(destination_gas_config_info)? {
            let mut destination_gas_config = DestinationGasConfig::verify_account_and_fetch_inner(program_id, destination_gas_config_info)?;

            destination_gas_config.gas_oracle = GasOracle {
                token_exchange_rate: config.gas_oracle.token_exchange_rate,
                gas_price: config.gas_oracle.gas_price,
            };
            destination_gas_config.gas_overhead = config.gas_overhead;
            DestinationGasConfigAccount::from(destination_gas_config).store(destination_gas_config_info, false)?;
        } else {
            let destination_gas_config_account = DestinationGasConfigAccount::from(DestinationGasConfig {
                domain_id,
                hook_id: interchain_gas_paymaster.hook_id,
                gas_oracle: GasOracle {
                    token_exchange_rate: config.gas_oracle.token_exchange_rate,
                    gas_price: config.gas_oracle.gas_price,
                },
                gas_overhead: config.gas_overhead,
                bump: destination_gas_config_bump,
            });

            create_pda_account(
                owner_info,
                destination_gas_config_account.size(),
                program_id,
                system_program_info,
                destination_gas_config_info,
                destination_gas_config_pda_seeds!(interchain_gas_paymaster.hook_id, domain_id.to_le_bytes(), destination_gas_config_bump),
            )?;

            destination_gas_config_account.store(destination_gas_config_info, false)?;
        }
    }

    msg!("Set destination gas configs for Interchain Gas Paymaster");
    Ok(())
}