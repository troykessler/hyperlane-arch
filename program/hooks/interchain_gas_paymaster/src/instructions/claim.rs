use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, program::{next_account_info}, pubkey::Pubkey};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster, InterchainGasPaymasterAccount};

/// Instruction data for the claim instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqClaim {}

/// Transfers the entire native token balance to the beneficiary.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The owner account.
/// 2. The beneficiary account.
pub fn claim(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _req: ReqClaim,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The owner account.
    let _owner_info = next_account_info(account_iter)?;

    // Account 2: The beneficiary account.
    let beneficiary_info = next_account_info(account_iter)?;

    assert_eq!(beneficiary_info.key, &interchain_gas_paymaster.beneficiary);

    let amount = interchain_gas_paymaster.balance;

    msg!("Sending {} lamport from {:?} to {:?}", amount, interchain_gas_paymaster_info.key, beneficiary_info.key);

    **interchain_gas_paymaster_info.try_borrow_mut_lamports()? -= amount;
    **beneficiary_info.try_borrow_mut_lamports()? += amount;

    interchain_gas_paymaster.balance = 0;
    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, false)?;

    msg!("Paid {} lamports to beneficiary", amount);
    Ok(())
}