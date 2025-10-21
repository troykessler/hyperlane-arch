use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster, InterchainGasPaymasterAccount};
use hyperlane_arch_utils::ownership::{AccessControl};

/// Instruction data for the set beneficiary instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetBeneficiary {
    /// The beneficiary that can receive native tokens paid into this program.
    pub beneficiary: Pubkey,
}

/// Sets the beneficiary of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
pub fn set_beneficiary(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqSetBeneficiary,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    interchain_gas_paymaster.ensure_owner_signer(owner_info)?;

    interchain_gas_paymaster.beneficiary = req.beneficiary;
    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, false)?;

    msg!("Set new beneficiary for Interchain Gas Paymaster");
    Ok(())
}