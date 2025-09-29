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
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_merkle_tree_hook::instructions::post_dispatch::ReqPostDispatch;
use hyperlane_arch_merkle_tree_hook::merkle_tree_hook_pda_seeds;
use hyperlane_arch_merkle_tree_hook::processor::MerkleTreeHookInstruction;
use crate::state::mailbox::{Mailbox, MailboxAccount};
use hyperlane_arch_utils::accounts::AccessControl;
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
use hyperlane_arch_utils::metadata::StandardHookMetadata;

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
    pub hook: Option<Pubkey>,
    pub hook_metadata: Option<StandardHookMetadata>,
}

/// Dispatches a message
///
/// Accounts:
/// 0. The mailbox account.
/// 1. The merkle tree hook account.
/// 2. The owner account.
pub fn dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqDispatch,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;
    let mut mailbox = Mailbox::verify_account_and_fetch_inner(program_id, mailbox_info)?;

    // Account 1: Merkle Tree Hook Program account.
    let merkle_tree_hook_program_info = next_account_info(account_iter)?;

    // Account 2: Merkle Tree Hook PDA account.
    let merkle_tree_hook_info = next_account_info(account_iter)?;

    // Account 3: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    mailbox.ensure_owner_signer(owner_info)?;

    let hyperlane_message = HyperlaneMessage::new(
        mailbox.nonce,
        mailbox.local_domain,
        Bytes32::from(owner_info.key.as_ref()),
        req.destination_domain,
        req.recipient_address,
        req.message_body,
    );

    let message_id = hyperlane_message.id();
    mailbox.latest_dispatched_message = message_id;
    mailbox.nonce += 1;

    if let Some(required_hook_id) = mailbox.required_hook {
        let result = invoke_signed(
            &Instruction {
                program_id: *merkle_tree_hook_program_info.key,
                data: borsh::to_vec(&MerkleTreeHookInstruction::PostDispatch(ReqPostDispatch {
                    metadata: req.hook_metadata.clone(),
                    message: hyperlane_message.clone(),
                }))?,
                accounts: vec![
                    AccountMeta::new(merkle_tree_hook_info.key.clone(), false),
                    AccountMeta::new(owner_info.key.clone(), true),
                ]
            },
            &[merkle_tree_hook_info.clone(), owner_info.clone()],
            &[merkle_tree_hook_pda_seeds!(required_hook_id)]
        );
        msg!("invoke result: {:?}", result);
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