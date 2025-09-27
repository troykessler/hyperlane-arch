use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::log::sol_log_slice;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MerkleTreeHookError};
use crate::state::merkle_tree_hook::{InsertedIntoTreeEvent, MerkleTreeHook, MerkleTreeHookAccount};
use hyperlane_arch_utils::message::{HyperlaneMessage};
use hyperlane_arch_utils::standard_hook::StandardHookMetadata;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqPostDispatch {
    /// The hook metadata.
    pub metadata: Option<StandardHookMetadata>,
    /// The hyperlane message.
    pub message: HyperlaneMessage,
}

/// Hook Post Dispatch.
///
/// Accounts:
/// 0. The merkle tree hook account.
/// 1. The payer and owner account.
pub fn post_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqPostDispatch,
) -> ProgramResult {
    msg!("hit post dispatch");
    let account_iter = &mut accounts.iter();

    // Account 0: Merkle Tree Hook PDA account.
    let merkle_tree_hook_info = next_account_info(account_iter)?;
    let mut merkle_tree_hook = MerkleTreeHook::verify_account_and_fetch_inner(program_id, merkle_tree_hook_info)?;

    // Account 1: The payer account.
    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MerkleTreeHookError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MerkleTreeHookError::UnauthorizedAccess.into());
    }

    let id = req.message.id();

    // let index = merkle_tree_hook.merkle_tree.count() as u32;
    // merkle_tree_hook.merkle_tree.insert(id.into());

    merkle_tree_hook.merkle_tree = id;

    msg!("hit1");

    MerkleTreeHookAccount::from(merkle_tree_hook).store(merkle_tree_hook_info, false)?;

    msg!("hit2");

    sol_log_slice(&borsh::to_vec(&InsertedIntoTreeEvent {
        id,
        index: 0,
    })?);

    msg!("Merkle Tree Hook post dispatch called");
    Ok(())
}