use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::log::sol_log_data;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::state::mailbox::{DispatchEvent, DispatchIdEvent, Mailbox};
use hyperlane_arch_utils::accounts::AccessControl;
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
use hyperlane_arch_utils::standard_hook::StandardHookMetadata;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqDispatch {
    pub destination_domain: u32,
    pub recipient_address: Bytes32,
    pub message_body: Vec<u8>,
    pub hook: Option<Pubkey>,
    pub hook_metadata: Option<StandardHookMetadata>,
}

/// Dispatches a message
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The owner account.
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
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    mailbox.ensure_owner_signer(owner_info)?;

    let hyperlane_message = HyperlaneMessage::new(
        mailbox.nonce,
        mailbox.local_domain,
        Bytes32::from(*owner_info.key),
        req.destination_domain,
        req.recipient_address,
        req.message_body,
    );

    let message_id = hyperlane_message.id();
    mailbox.latest_dispatched_message = message_id;
    mailbox.nonce += 1;

    // TODO: call hooks

    sol_log_data(&borsh::to_vec(&DispatchIdEvent {
        message_id,
        sequence: hyperlane_message.nonce,
    })?);

    sol_log_data(&borsh::to_vec(&DispatchEvent {
        destination: req.destination_domain,
        recipient: req.recipient_address,
        sequence: hyperlane_message.nonce,
        message: hyperlane_message.into()
    })?);

    msg!("Mailbox dispatched message id {:x?}", message_id);
    Ok(())
}