use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    instruction::Instruction,
    pubkey::Pubkey,
};
use arch_program::account::AccountMeta;
use arch_program::log::{sol_log_slice};
use arch_program::program::{invoke_signed};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::state::mailbox::{Mailbox, MailboxAccount};
use hyperlane_arch_utils::{hook_pda_seeds, mailbox_pda_seeds};
use hyperlane_arch_utils::interfaces::{HookInstruction, ReqPostDispatch};
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
use hyperlane_arch_utils::metadata::StandardHookMetadata;
use crate::error::MailboxError;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct DispatchIdEvent {
    pub message_id: Bytes32,
    pub sequence: u32,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct DispatchEvent {
    pub destination: u32,
    pub recipient: Bytes32,
    pub message: Vec<u8>,
    pub sequence: u32,
}

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqDispatch {
    pub destination_domain: u32,
    pub recipient_address: Bytes32,
    pub message_body: Vec<u8>,
    pub hook: Option<Bytes32>,
    pub hook_metadata: Option<StandardHookMetadata>,
}

/// Dispatches a message
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The owner account.
/// 2. The system program account.
/// 3. The required hook account.
/// 4. The required hook program account.
/// 5. The default hook account.
/// 6. The default hook program account.
/// 7. The destination gas config account.
pub fn dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mut mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: The owner account.
    let payer_info = next_account_info(account_iter)?;

    // Account 2: Required Hook PDA account.
    let system_program_info = next_account_info(account_iter)?;

    // Account 3: Required Hook PDA account.
    let required_hook_info = next_account_info(account_iter)?;

    // Account 4: Required Hook program.
    let required_hook_program_info = next_account_info(account_iter)?;

    // Account 5: Default Hook PDA account.
    let default_hook_info = next_account_info(account_iter)?;

    // Account 6: Default Hook program.
    let default_hook_program_info = next_account_info(account_iter)?;

    // Account 7: Destination Gas Config account.
    let destination_gas_config_info = next_account_info(account_iter)?;

    let hyperlane_message = HyperlaneMessage::new(
        mailbox.nonce,
        mailbox.local_domain,
        Bytes32::from(payer_info.key.as_ref()),
        req.destination_domain,
        req.recipient_address,
        req.message_body,
    );

    let message_id = hyperlane_message.id();
    mailbox.latest_dispatched_message = message_id;
    mailbox.nonce += 1;

    if mailbox.required_hook.is_none() {
        return Err(MailboxError::RequiredHookNotSet.into());
    }

    if let Some(required_hook_id) = mailbox.required_hook {
        // check if provided ism program is the actual owner of the provided ism pda account
        if !required_hook_info.owner.eq(required_hook_program_info.key) {
            return Err(ProgramError::InvalidArgument);
        }

        // check if provided ism is the actual default ism
        let (required_hook_pubkey, _) = Pubkey::find_program_address(hook_pda_seeds!(required_hook_id), required_hook_program_info.key);

        if !required_hook_info.key.eq(&required_hook_pubkey) {
            return Err(ProgramError::InvalidArgument);
        }

        let result = invoke_signed(
            &Instruction {
                program_id: required_hook_program_info.key.clone(),
                data: borsh::to_vec(&HookInstruction::PostDispatch(ReqPostDispatch {
                    metadata: req.hook_metadata.clone(),
                    message: hyperlane_message.clone(),
                }))?,
                accounts: vec![
                    AccountMeta::new(required_hook_info.key.clone(), false),
                    AccountMeta::new(payer_info.key.clone(), true),
                    AccountMeta::new(mailbox_info.key.clone(), true),
                    AccountMeta::new(system_program_info.key.clone(), false),
                    AccountMeta::new(destination_gas_config_info.key.clone(), false),
                ]
            },
            &[required_hook_info.clone(), payer_info.clone(), mailbox_info.clone(), system_program_info.clone(), destination_gas_config_info.clone()],
            &[mailbox_pda_seeds!(mailbox.mailbox_id, mailbox.bump)]
        );
        msg!("required hook invoke result: {:?}", result);
    }

    let default_hook = req.hook.or(mailbox.default_hook);
    if let Some(default_hook_id) = default_hook {
        // check if provided ism program is the actual owner of the provided ism pda account
        if !default_hook_info.owner.eq(default_hook_program_info.key) {
            return Err(ProgramError::InvalidArgument);
        }

        // check if provided ism is the actual default ism
        let (default_hook_pubkey, _) = Pubkey::find_program_address(hook_pda_seeds!(default_hook_id), default_hook_program_info.key);

        if !default_hook_info.key.eq(&default_hook_pubkey) {
            return Err(ProgramError::InvalidArgument);
        }

        let result = invoke_signed(
            &Instruction {
                program_id: default_hook_program_info.key.clone(),
                data: borsh::to_vec(&HookInstruction::PostDispatch(ReqPostDispatch {
                    metadata: req.hook_metadata.clone(),
                    message: hyperlane_message.clone(),
                }))?,
                accounts: vec![
                    AccountMeta::new(default_hook_info.key.clone(), false),
                    AccountMeta::new(payer_info.key.clone(), true),
                    AccountMeta::new(mailbox_info.key.clone(), true),
                    AccountMeta::new(system_program_info.key.clone(), false),
                    AccountMeta::new(destination_gas_config_info.key.clone(), false),
                ]
            },
            &[default_hook_info.clone(), payer_info.clone(), mailbox_info.clone(), system_program_info.clone(), destination_gas_config_info.clone()],
            &[mailbox_pda_seeds!(mailbox.mailbox_id, mailbox.bump)]
        );
        msg!("default hook invoke result: {:?}", result);
    }

    MailboxAccount::from(mailbox).store(mailbox_info, false)?;

    sol_log_slice(&borsh::to_vec(&DispatchIdEvent {
        message_id,
        sequence: hyperlane_message.nonce,
    })?);

    sol_log_slice(&borsh::to_vec(&DispatchEvent {
        destination: req.destination_domain,
        recipient: req.recipient_address,
        sequence: hyperlane_message.nonce,
        message: hyperlane_message.into()
    })?);

    msg!("Mailbox dispatched message id {:x?}", message_id);
    Ok(())
}