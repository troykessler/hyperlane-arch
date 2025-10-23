use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::ValidatorAnnounceError;
use crate::state::validator_announce::{ValidatorAnnounce, ValidatorAnnounceAccount};
use crate::{validator_announce_pda_seeds};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::message::Bytes32;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the validator announce.
    pub validator_announce_id: Bytes32,
    /// The id of the mailbox
    pub mailbox_id: Bytes32,
    /// The local domain of the ValidatorAnnounce. // TODO: fetch this from mailbox program?
    pub local_domain: u32,
}

/// Creates a Validator Announce.
///
/// Accounts:
/// 0. The validator announce account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let validator_announce_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(ValidatorAnnounceError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(ValidatorAnnounceError::UnauthorizedAccess.into());
    }

    let (validator_announce_key, validator_announce_bump) =
        Pubkey::find_program_address(validator_announce_pda_seeds!(req.validator_announce_id), program_id);

    assert!(validator_announce_info.key.eq(&validator_announce_key));

    if is_pda_account_initialized(validator_announce_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let validator_announce_account = ValidatorAnnounceAccount::from(ValidatorAnnounce {
        validator_announce_id: req.validator_announce_id,
        mailbox_id: req.mailbox_id,
        local_domain: req.local_domain,
        bump: validator_announce_bump,
    });

    create_pda_account(
        payer_info,
        validator_announce_account.size(),
        program_id,
        system_program_info,
        validator_announce_info,
        validator_announce_pda_seeds!(req.validator_announce_id, validator_announce_bump),
    )?;

    validator_announce_account.store(validator_announce_info, false)?;

    msg!("ValidatorAnnounce {} initialized", validator_announce_info.key.to_string());
    Ok(())
}