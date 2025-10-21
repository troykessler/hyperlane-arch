use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program::{next_account_info},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::ownership::{AccessControl, ReqTransferOwnership};
use crate::state::mailbox::{Mailbox, MailboxAccount};

/// Sets the owner of the Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The owner account.
pub fn transfer_ownership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqTransferOwnership,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mut mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;

    mailbox.transfer_ownership(owner_info, Some(req.new_owner))?;
    MailboxAccount::from(mailbox).store(mailbox_info, false)?;

    Ok(())
}