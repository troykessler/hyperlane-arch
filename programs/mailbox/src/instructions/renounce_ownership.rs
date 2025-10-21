use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program::{next_account_info},
    pubkey::Pubkey,
};
use crate::state::mailbox::{Mailbox, MailboxAccount};
use hyperlane_arch_utils::ownership::{AccessControl, ReqRenounceOwnership};

/// Renounces the owner of the Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The owner account.
pub fn renounce_ownership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _req: ReqRenounceOwnership,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mut mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;

    mailbox.renounce_ownership(owner_info)?;
    MailboxAccount::from(mailbox).store(mailbox_info, false)?;

    Ok(())
}