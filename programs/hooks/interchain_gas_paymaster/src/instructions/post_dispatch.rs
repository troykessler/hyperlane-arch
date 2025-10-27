use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use arch_program::program::next_account_info;
use hyperlane_arch_utils::interfaces::ReqPostDispatch;
use crate::error::InterchainGasPaymasterError;
use crate::instructions::pay_for_gas::{pay_for_gas, ReqPayForGas};
use crate::state::interchain_gas_paymaster::{IDestinationGasConfig, InterchainGasPaymaster, DEFAULT_GAS};

/// Post dispatch of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The mailbox account.
/// 3. The system program account.
pub fn post_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqPostDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The payer account.
    let payer_info = next_account_info(account_iter)?;

    // Account 2: The mailbox account.
    let _ = next_account_info(account_iter)?;

    // Account 3: The system account.
    let system_program_info = next_account_info(account_iter)?;

    if !interchain_gas_paymaster.destination_gas_configs.contains_key(&req.message.destination) {
        return Err(InterchainGasPaymasterError::DomainIdNotFound.into());
    }

    let destination_gas_config = interchain_gas_paymaster.destination_gas_configs.get(&req.message.destination).unwrap();

    let gas_limit = req.metadata.map(|x| x.gas_limit).unwrap_or_else(||DEFAULT_GAS);
    let gas_limit = destination_gas_config.destination_gas_limit(gas_limit)?;

    pay_for_gas(
        program_id,
        &[
            interchain_gas_paymaster_info.clone(),
            payer_info.clone(),
            system_program_info.clone(),
        ],
        ReqPayForGas {
            message_id: req.message.id(),
            destination_domain: req.message.destination,
            gas_limit,
        }
    )
}