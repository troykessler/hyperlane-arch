use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, pubkey::Pubkey};
use arch_program::program::{next_account_info, set_return_data};
use hyperlane_arch_utils::interfaces::ReqQuoteDispatch;
use crate::error::InterchainGasPaymasterError;
use crate::state::interchain_gas_paymaster::{IDestinationGasConfig, InterchainGasPaymaster, DEFAULT_GAS};

/// Post dispatch of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
pub fn quote_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqQuoteDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    if !interchain_gas_paymaster.destination_gas_configs.contains_key(&req.message.destination) {
        return Err(InterchainGasPaymasterError::DomainIdNotFound.into());
    }

    let destination_gas_config = interchain_gas_paymaster.destination_gas_configs.get(&req.message.destination).unwrap();

    let gas_limit = req.metadata.map(|x| x.gas_limit).unwrap_or_else(||DEFAULT_GAS);
    let gas_limit = destination_gas_config.destination_gas_limit(gas_limit)?;

    let quote_lamports = destination_gas_config.quote_gas_payment(gas_limit)?;
    set_return_data(quote_lamports.to_le_bytes().as_slice());

    msg!("Interchain Gas Paymaster quote dispatch called");
    Ok(())
}