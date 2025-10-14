use arch_program::account::{AccountInfo, AccountMeta};
use arch_program::entrypoint::ProgramResult;
use arch_program::instruction::Instruction;
use arch_program::msg;
use arch_program::program::{invoke, next_account_info};
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{create_pda_account, SizedData};
use hyperlane_arch_utils::interfaces::{IsmInstruction, ReqIsmVerify};
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage, MESSAGE_VERSION};
use crate::error::MailboxError;
use crate::{processed_message_pda_seeds};
use crate::state::mailbox::Mailbox;
use crate::state::processed_message::{ProcessedMessage, ProcessedMessageAccount};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ProcessIdEvent {
    pub message_id: Bytes32,
    pub sequence: u32,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ProcessEvent {
    pub origin: u32,
    pub sender: Bytes32,
    pub recipient: Bytes32,
    pub sequence: u32,
}

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqProcess {
    pub metadata: Vec<u8>,
    pub raw_message: Vec<u8>,
}

/// Dispatches a message
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The processed message account.
/// 2. The owner account.
/// 3. The system program account.
pub fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqProcess,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: Processed Message PDA account.
    let processed_message_info = next_account_info(account_iter)?;

    // Account 2: Signer account.
    let payer_info = next_account_info(account_iter)?;

    // Account 3: System account.
    let system_program_info = next_account_info(account_iter)?;

    // Account 4: ISM PDA account.
    let ism_info = next_account_info(account_iter)?;

    // Account 5: ISM program.
    let ism_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    let message: HyperlaneMessage = req.raw_message.clone().into();

    if mailbox.local_domain != message.destination {
        return Err(MailboxError::InvalidDomain.into());
    }

    if message.version != MESSAGE_VERSION {
        return Err(MailboxError::InvalidMessageVersion.into());
    }

    let message_id = message.id();

    let (processed_message_key, processed_message_bump) =
        Pubkey::find_program_address(processed_message_pda_seeds!(message_id), program_id);

    assert!(processed_message_info.key.eq(&processed_message_key));

    if !ProcessedMessage::verify_account_uninitialized(processed_message_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let processed_message_account = ProcessedMessageAccount::from(ProcessedMessage {
        message_id,
        bump: processed_message_bump,
    });

    create_pda_account(
        payer_info,
        processed_message_account.size(),
        program_id,
        system_program_info,
        processed_message_info,
        processed_message_pda_seeds!(message_id, processed_message_bump),
    )?;

    processed_message_account.store(processed_message_info, false)?;

    // TODO: get recipient ism from recipient address
    let recipient_ism = mailbox.default_ism.unwrap();

    // check if provided ism program is the actual owner of the provided ism pda account
    if !ism_info.owner.eq(ism_program_info.key) {
        return Err(ProgramError::InvalidArgument);
    }

    // check if provided ism is the actual default ism
    let (recipient_ism_pubkey, _) = Pubkey::find_program_address(ism_pda_seeds!(recipient_ism), ism_program_info.key);

    if !ism_info.key.eq(&recipient_ism_pubkey) {
        return Err(ProgramError::InvalidArgument);
    }

    if !ism_info.owner.eq(ism_program_info.key) {
        return Err(ProgramError::InvalidArgument);
    }

    let result = invoke(
        &Instruction {
            program_id: ism_program_info.key.clone(),
            data: borsh::to_vec(&IsmInstruction::Verify(ReqIsmVerify {
                metadata: req.metadata,
                message: req.raw_message,
            }))?,
            accounts: vec![
                AccountMeta::new(ism_info.key.clone(), false),
                AccountMeta::new(payer_info.key.clone(), true),
            ]
        },
        &[ism_info.clone(), payer_info.clone()],
    );
    msg!("invoke result: {:?}", result);

    msg!("Mailbox processes message id {:x?}", message_id);
    Ok(())
}