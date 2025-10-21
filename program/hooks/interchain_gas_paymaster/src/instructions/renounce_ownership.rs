use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program::{next_account_info},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::ownership::{AccessControl, ReqRenounceOwnership};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster, InterchainGasPaymasterAccount};

/// Renounces the owner of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
pub fn renounce_ownership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _req: ReqRenounceOwnership,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;

    interchain_gas_paymaster.renounce_ownership(owner_info)?;
    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, false)?;

    Ok(())
}