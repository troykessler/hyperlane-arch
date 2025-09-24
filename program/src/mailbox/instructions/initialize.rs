use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    program::invoke_signed,
    system_instruction,
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::error::MailboxError;
use crate::mailbox::state::mailbox::MailboxAccount;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqInitialize {
    /// The local domain of the Mailbox.
    pub local_domain: u32,
}

/// Initializes the Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The signer and owner account.
/// 2. The system program account.
pub fn initialize(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    init: ReqInitialize,
    _tx_hex: &[u8],
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let mailbox_account = next_account_info(account_iter)?;
    let signer_account = next_account_info(account_iter)?;
    let system_program = next_account_info(account_iter)?;

    // Verify account permissions
    if !signer_account.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !signer_account.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    let (mailbox_pda, mailbox_bump) =
        Pubkey::find_program_address(&[MailboxAccount::SEED_PREFIX.as_bytes()], program_id);

    assert!(mailbox_account.key.eq(&mailbox_pda));

    invoke_signed(
        &system_instruction::create_account(
            signer_account.key,
            mailbox_account.key,
            0,
            MailboxAccount::SIZE as u64,
            program_id,
        ),
        &[
            signer_account.clone(),
            signer_account.clone(),
            system_program.clone()
        ],
        &[&[
            MailboxAccount::SEED_PREFIX.as_bytes(),
            signer_account.key.as_ref(),
            &[mailbox_bump],
        ]],
    )?;

    let mailbox_data = &mut MailboxAccount::try_from_slice(&mailbox_account.data.borrow())?;
    mailbox_data.local_domain = init.local_domain;
    mailbox_data.serialize(&mut &mut mailbox_account.data.borrow_mut()[..])?;

    msg!("Mailbox initialized with local domain: {}", mailbox_data.local_domain);
    Ok(())
}