use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::mailbox::{Mailbox, MailboxAccount};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::ownership::AccessControl;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetRequiredHook {
    /// The new required hook of the Mailbox.
    pub required_hook: Bytes32,
}

/// Sets the default hook for the Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The owner account.
pub fn set_required_hook(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqSetRequiredHook,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mut mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    mailbox.ensure_owner_signer(owner_info)?;

    mailbox.required_hook = Some(req.required_hook);
    MailboxAccount::from(mailbox).store(mailbox_info, false)?;

    msg!("Set required Hook for Mailbox");
    Ok(())
}