use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::log::sol_log_slice;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::message::Bytes32;
use crate::error::InterchainGasPaymasterError;
use crate::state::destination_gas_config::{DestinationGasConfig, Quote};
use crate::state::interchain_gas_paymaster::{GasPaymentEvent, InterchainGasPaymaster, InterchainGasPaymasterAccount};

/// Instruction data for the set beneficiary instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqPayForGas {
    pub message_id: Bytes32,
    pub destination_domain: u32,
    pub gas_limit: u128,
}

/// Pays for gas in the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The destination gas config account.
pub fn pay_for_gas(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqPayForGas,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The payer account.
    let payer_info = next_account_info(account_iter)?;

    // Account 2: The destination gas config account.
    let destination_gas_config_info = next_account_info(account_iter)?;

    let destination_gas_config = DestinationGasConfig::verify_account_and_fetch_inner(program_id, destination_gas_config_info)?;
    let quote_lamports = destination_gas_config.quote_gas_payment(req.gas_limit)?;

    if **payer_info.try_borrow_lamports()? < quote_lamports {
        return Err(InterchainGasPaymasterError::InsufficientGasPayment.into());
    }

    **payer_info.try_borrow_mut_lamports()? -= quote_lamports;
    **interchain_gas_paymaster_info.try_borrow_mut_lamports()? += quote_lamports;

    interchain_gas_paymaster.balance += quote_lamports;
    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, false)?;

    sol_log_slice(&borsh::to_vec(&GasPaymentEvent {
        message_id: req.message_id,
        destination_domain_id: req.destination_domain,
        gas_limit: req.gas_limit,
        required_payment: quote_lamports,
    })?);

    msg!("Paid for gas with {} lamports", quote_lamports);
    Ok(())
}