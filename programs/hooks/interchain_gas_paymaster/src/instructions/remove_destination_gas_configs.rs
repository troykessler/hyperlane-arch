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

/// Instruction data for the set destination gas configs instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqRemoveDestinationGasConfigs {
    /// The destination gas configs to remove from the igp
    pub domain_ids: Vec<u32>,
}

/// Removes the destination gas configs of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
pub fn remove_destination_gas_configs(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqRemoveDestinationGasConfigs,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: IGP PDA account.
    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let mut interchain_gas_paymaster = InterchainGasPaymaster::verify_account_and_fetch_inner(program_id, interchain_gas_paymaster_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    interchain_gas_paymaster.ensure_owner_signer(owner_info)?;

    for domain_id in req.domain_ids {
        if !interchain_gas_paymaster.destination_gas_configs.contains_key(&domain_id) {
            // TODO: do we want to throw an error when the user supplies domains which don't exist?
            continue
        }

        interchain_gas_paymaster.destination_gas_configs.remove(&domain_id);
    }

    // TODO: can we refund some gas if we free up some space again?
    InterchainGasPaymasterAccount::from(interchain_gas_paymaster).store(interchain_gas_paymaster_info, false)?;

    msg!("Removed destination gas configs for Interchain Gas Paymaster");
    Ok(())
}