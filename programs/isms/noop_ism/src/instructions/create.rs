use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{NoopIsmError};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;
use crate::state::noop_ism::{NoopIsm, NoopIsmAccount};

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the ism
    pub ism_id: Bytes32,
}

/// Creates a Noop ISM.
///
/// Accounts:
/// 0. The message id multisig ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let noop_ism_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(NoopIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(NoopIsmError::UnauthorizedAccess.into());
    }

    let (noop_ism_key, noop_ism_bump) =
        Pubkey::find_program_address(ism_pda_seeds!(req.ism_id), program_id);

    assert!(noop_ism_info.key.eq(&noop_ism_key));

    if is_pda_account_initialized(noop_ism_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let noop_ism_account = NoopIsmAccount::from(NoopIsm {
        noop_ism_id: req.ism_id,
        module_type: IsmTypes::Null,
        bump: noop_ism_bump,
    });

    create_pda_account(
        payer_info,
        noop_ism_account.size(),
        program_id,
        system_program_info,
        noop_ism_info,
        ism_pda_seeds!(req.ism_id, noop_ism_bump),
    )?;

    noop_ism_account.store(noop_ism_info, false)?;

    msg!("Noop Ism {} initialized", noop_ism_info.key.to_string());
    Ok(())
}