use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster};
use hyperlane_arch_utils::accounts::{close_pda_account};
use hyperlane_arch_utils::ownership::{AccessControl};
use crate::destination_gas_config_pda_seeds;
use crate::state::destination_gas_config::{DestinationGasConfig};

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
/// 2. The system program account.
/// 3-n. The destination gas config accounts.
pub fn remove_destination_gas_configs(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqRemoveDestinationGasConfigs,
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

    for domain_id in req.domain_ids {
        let destination_gas_config_info = next_account_info(account_iter)?;

        let (destination_gas_config_key, destination_gas_config_bump) =
            Pubkey::find_program_address(destination_gas_config_pda_seeds!(interchain_gas_paymaster.hook_id, domain_id.to_le_bytes()), program_id);

        assert!(destination_gas_config_info.key.eq(&destination_gas_config_key));

        let _ = DestinationGasConfig::verify_account_and_fetch_inner(program_id, destination_gas_config_info)?;

        // TODO: this fails, how to close pda accounts?
        close_pda_account(
            owner_info,
            system_program_info,
            destination_gas_config_info,
            destination_gas_config_pda_seeds!(interchain_gas_paymaster.hook_id, domain_id.to_le_bytes(), destination_gas_config_bump),
        )?;
    }

    msg!("Removed destination gas configs for Interchain Gas Paymaster");
    Ok(())
}