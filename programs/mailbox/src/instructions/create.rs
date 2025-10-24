use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::MailboxError;
use crate::state::mailbox::{Mailbox, MailboxAccount};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::mailbox_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the mailbox
    pub mailbox_id: Bytes32,
    /// The local domain of the Mailbox.
    pub local_domain: u32,
}

/// Creates a Mailbox.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let mailbox_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    let (mailbox_key, mailbox_bump) =
        Pubkey::find_program_address(mailbox_pda_seeds!(req.mailbox_id), program_id);

    assert!(mailbox_info.key.eq(&mailbox_key));

    if is_pda_account_initialized(mailbox_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let mailbox_account = MailboxAccount::from(Mailbox {
        mailbox_id: req.mailbox_id,
        local_domain: req.local_domain,
        nonce: 0,

        default_ism: None,
        default_hook: None,
        required_hook: None,

        latest_dispatched_message: Bytes32::zero(),
        process_sequence: 0,

        owner: Some(*payer_info.key),
        bump: mailbox_bump,
    });

    create_pda_account(
        payer_info,
        mailbox_account.size(),
        program_id,
        system_program_info,
        mailbox_info,
        mailbox_pda_seeds!(req.mailbox_id, mailbox_bump),
    )?;

    mailbox_account.store(mailbox_info, false)?;

    msg!("Mailbox {} initialized with local domain: {}", mailbox_info.key.to_string(), req.local_domain);
    Ok(())
}