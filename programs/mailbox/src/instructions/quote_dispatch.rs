use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::account::AccountMeta;
use arch_program::instruction::Instruction;
use arch_program::program::{invoke};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::hook_pda_seeds;
use hyperlane_arch_utils::interfaces::{HookInstruction, ReqQuoteDispatch as ReqHookQuoteDispatch};
use crate::state::mailbox::{Mailbox};
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
use hyperlane_arch_utils::metadata::StandardHookMetadata;

/// Instruction data for the quote dispatch instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqQuoteDispatch {
    pub destination_domain: u32,
    pub recipient_address: Bytes32,
    pub message_body: Vec<u8>,
    pub hook: Option<Bytes32>,
    pub hook_metadata: Option<StandardHookMetadata>,
}

// TODO: get_return_data currently fails with gas limit
/// Returns the quote for a message.
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The sender account.
/// 3. The required hook account.
/// 4. The required hook program account.
/// 5. The default hook account.
/// 6. The default hook program account.
/// 4. The destination gas config account.
pub fn quote_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqQuoteDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: The required hook account.
    // TODO: Assert that the claimed caller address is indeed the caller of the dispatch function.
    let sender_info = next_account_info(account_iter)?;

    // Account 2: Required Hook PDA account.
    let required_hook_info = next_account_info(account_iter)?;

    // Account 3: Required Hook program.
    let required_hook_program_info = next_account_info(account_iter)?;

    // Account 4: Default Hook PDA account.
    let default_hook_info = next_account_info(account_iter)?;

    // Account 5: Default Hook program.
    let default_hook_program_info = next_account_info(account_iter)?;

    // Account 6: The Destination Gas Config account.
    let destination_gas_config_info = next_account_info(account_iter)?;

    let hyperlane_message = HyperlaneMessage::new(
        mailbox.nonce,
        mailbox.local_domain,
        Bytes32::from(sender_info.key.as_ref()),
        req.destination_domain,
        req.recipient_address,
        req.message_body,
    );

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

        let result = invoke(
            &Instruction {
                program_id: required_hook_program_info.key.clone(),
                data: borsh::to_vec(&HookInstruction::QuoteDispatch(ReqHookQuoteDispatch {
                    metadata: req.hook_metadata.clone(),
                    message: hyperlane_message.clone(),
                }))?,
                accounts: vec![
                    AccountMeta::new(required_hook_info.key.clone(), false),
                    AccountMeta::new(destination_gas_config_info.key.clone(), false),
                ]
            },
            &[required_hook_info.clone(), destination_gas_config_info.clone()],
        );
        msg!("required hook invoke result: {:?}", result);
    }

    if let Some(default_hook_id) = req.hook.or(mailbox.default_hook){
        // check if provided ism program is the actual owner of the provided ism pda account
        if !default_hook_info.owner.eq(default_hook_program_info.key) {
            return Err(ProgramError::InvalidArgument);
        }

        // check if provided ism is the actual default ism
        let (default_hook_pubkey, _) = Pubkey::find_program_address(hook_pda_seeds!(default_hook_id), default_hook_program_info.key);

        if !default_hook_info.key.eq(&default_hook_pubkey) {
            return Err(ProgramError::InvalidArgument);
        }

        let result = invoke(
            &Instruction {
                program_id: default_hook_program_info.key.clone(),
                data: borsh::to_vec(&HookInstruction::QuoteDispatch(ReqHookQuoteDispatch {
                    metadata: req.hook_metadata.clone(),
                    message: hyperlane_message.clone(),
                }))?,
                accounts: vec![
                    AccountMeta::new(default_hook_info.key.clone(), false),
                    AccountMeta::new(destination_gas_config_info.key.clone(), false),
                ]
            },
            &[default_hook_info.clone(), destination_gas_config_info.clone()],
        );
        msg!("default hook invoke result: {:?}", result);
    }

    msg!("Quote Dispatch");
    Ok(())
}