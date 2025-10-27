use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, program::{next_account_info}, pubkey::Pubkey, system_instruction};
use arch_program::program::invoke;
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::SizedData;
use crate::state::interchain_gas_paymaster::{DestinationGasConfig, GasOracle, InterchainGasPaymaster, InterchainGasPaymasterAccount};
use hyperlane_arch_utils::ownership::{AccessControl};

/// Instruction data for the set destination gas configs instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetDestinationGasConfigs {
    /// The destination gas configs to set in the igp
    pub configs: Vec<(u32, DestinationGasConfig)>,
}

/// Sets the destination gas configs of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn set_destination_gas_configs(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqSetDestinationGasConfigs,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    msg!("interchain_gas_paymaster size {}", interchain_gas_paymaster_info.data.borrow().len());

    // Account 1: The payer account.
    let payer_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    interchain_gas_paymaster.ensure_owner_signer(payer_info)?;

    // Account 2: The system program account.
    let system_program_info = next_account_info(account_iter)?;

    for (domain_id, config) in req.configs {
        interchain_gas_paymaster.destination_gas_configs.insert(domain_id, DestinationGasConfig {
            gas_oracle: GasOracle {
                token_exchange_rate: config.gas_oracle.token_exchange_rate,
                gas_price: config.gas_oracle.gas_price,
            },
            gas_overhead: config.gas_overhead,
        });
    }

    // TODO: get the real rent excempt amount from validator_storage_locations.size() since minimum_rent() is not accurate, using 20 for now
    let needed_lamports = (interchain_gas_paymaster.size() * 20) as u64 - interchain_gas_paymaster_info.lamports();

    if **payer_info.try_borrow_lamports()? < needed_lamports {
        return Err(ProgramError::InsufficientFunds.into());
    }

    msg!("Sending {} lamports from {:?} to {:?}", needed_lamports, payer_info.key, interchain_gas_paymaster_info.key);

    let result = invoke(
        &system_instruction::transfer(payer_info.key, interchain_gas_paymaster_info.key, needed_lamports),
        &[payer_info.clone(), interchain_gas_paymaster_info.clone(), system_program_info.clone()],
    );
    msg!("Transfer result: {:?}", result);

    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, true)?;

    msg!("Set destination gas configs for Interchain Gas Paymaster");
    Ok(())
}