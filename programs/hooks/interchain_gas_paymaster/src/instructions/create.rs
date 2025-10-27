use std::collections::BTreeMap;
use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{InterchainGasPaymasterError};
use crate::state::interchain_gas_paymaster::{InterchainGasPaymaster, InterchainGasPaymasterAccount};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::hook_pda_seeds;
use hyperlane_arch_utils::types::HookTypes;
use hyperlane_arch_utils::message::Bytes32;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the igp
    pub hook_id: Bytes32,
    /// The beneficiary that can receive native tokens paid into this program.
    pub beneficiary: Pubkey,
}

/// Creates an Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let interchain_gas_paymaster_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(InterchainGasPaymasterError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(InterchainGasPaymasterError::UnauthorizedAccess.into());
    }

    let (interchain_gas_paymaster_key, interchain_gas_paymaster_bump) =
        Pubkey::find_program_address(hook_pda_seeds!(req.hook_id), program_id);

    assert!(interchain_gas_paymaster_info.key.eq(&interchain_gas_paymaster_key));

    if is_pda_account_initialized(interchain_gas_paymaster_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let interchain_gas_paymaster_account = InterchainGasPaymasterAccount::from(InterchainGasPaymaster {
        hook_id: req.hook_id,
        beneficiary: req.beneficiary,
        hook_type: HookTypes::INTERCHAINGASPAYMASTER,
        balance: 0,
        
        destination_gas_configs: BTreeMap::new(),

        owner: Some(*payer_info.key),
        bump: interchain_gas_paymaster_bump,
    });

    create_pda_account(
        payer_info,
        interchain_gas_paymaster_account.size(),
        program_id,
        system_program_info,
        interchain_gas_paymaster_info,
        hook_pda_seeds!(req.hook_id, interchain_gas_paymaster_bump),
    )?;

    interchain_gas_paymaster_account.store(interchain_gas_paymaster_info, false)?;

    msg!("Interchain Gas Paymaster {} initialized", interchain_gas_paymaster_info.key.to_string());
    Ok(())
}