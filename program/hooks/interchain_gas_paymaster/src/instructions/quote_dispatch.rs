use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, pubkey::Pubkey};
use arch_program::program::{next_account_info, set_return_data};
use hyperlane_arch_utils::interfaces::ReqQuoteDispatch;
use crate::state::destination_gas_config::{DestinationGasConfig, Quote};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster, DEFAULT_GAS};

/// Post dispatch of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The destination gas config account.
pub fn quote_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqQuoteDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The destination gas config account.
    let destination_gas_config_info = next_account_info(account_iter)?;
    let destination_gas_config = DestinationGasConfig::verify_account_and_fetch_inner(program_id, destination_gas_config_info)?;

    let gas_limit = req.metadata.map(|x| x.gas_limit).unwrap_or_else(||DEFAULT_GAS);
    let gas_limit = gas_limit as u128 + destination_gas_config.gas_overhead;

    let destination_gas_config = DestinationGasConfig::verify_account_and_fetch_inner(program_id, destination_gas_config_info)?;
    let quote_lamports = destination_gas_config.quote_gas_payment(gas_limit)?;
    set_return_data(quote_lamports.to_le_bytes().as_slice());

    msg!("Interchain Gas Paymaster quote dispatch called");
    Ok(())
}