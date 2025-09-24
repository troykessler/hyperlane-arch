use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::error::MailboxError;
use crate::mailbox::state::mailbox::MailboxAccount;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetDefaultIsm {
    /// The new default ISM of the Mailbox.
    pub default_ism: Pubkey,
}

/// Sets the default ISM for the Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The signer and owner account.
pub fn set_default_ism(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    data: ReqSetDefaultIsm,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let mailbox_account = next_account_info(account_iter)?;
    let signer_account = next_account_info(account_iter)?;

    // Verify account permissions
    if !signer_account.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !signer_account.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    let (mailbox_pda, _mailbox_bump) =
        Pubkey::find_program_address(&[MailboxAccount::SEED_PREFIX.as_bytes()], program_id);

    assert!(mailbox_account.key.eq(&mailbox_pda));

    let mailbox_data = &mut MailboxAccount::try_from_slice(&mailbox_account.data.borrow())?;
    mailbox_data.default_ism = Some(data.default_ism);
    mailbox_data.serialize(&mut &mut mailbox_account.data.borrow_mut()[..])?;

    msg!("Set default ISM for Mailbox");
    Ok(())
}