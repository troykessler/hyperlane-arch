use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    program_error::ProgramError,
    pubkey::Pubkey,
};
use crate::utils::utils::{handle_bitcoin_transaction};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::error::MailboxError;
use crate::mailbox::state::mailbox::MailboxAccount;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct Initialize {
    /// The local domain of the Mailbox.
    pub local_domain: u32,
}

/// Initializes the Mailbox.
///
/// Accounts:
/// 0. `[writable]` The Mailbox account.
pub fn initialize(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    init: Initialize,
    tx_hex: &[u8],
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: The mailbox account.
    let mailbox_account = next_account_info(account_iter)?;

    // Verify account permissions
    if !mailbox_account.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !mailbox_account.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    // Check if account is already initialized
    if mailbox_account.data.borrow().len() >= MailboxAccount::SIZE {
        let existing_data = MailboxAccount::try_from_slice(&mailbox_account.data.borrow());
        if existing_data.is_ok() {
            msg!("Mailbox account already initialized");
            return Err(MailboxError::InvalidAccount.into());
        }
    }

    // Initialize Mailbox account
    let mailbox_data = MailboxAccount::new(init.local_domain);

    // Ensure account has enough space
    if mailbox_account.data.borrow().len() < MailboxAccount::SIZE {
        mailbox_account.realloc(MailboxAccount::SIZE, true)?;
    }

    // Serialize and store data
    let serialized_data = borsh::to_vec(&mailbox_data)
        .map_err(|_| ProgramError::InvalidAccountData)?;

    mailbox_account.data.borrow_mut()[..serialized_data.len()]
        .copy_from_slice(&serialized_data);

    msg!("Mailbox initialized with local domain: {}", mailbox_data.local_domain);

    // Handle Bitcoin transaction
    handle_bitcoin_transaction(mailbox_account, tx_hex)?;

    Ok(())
}