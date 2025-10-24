use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::log::sol_log_slice;
use hyperlane_arch_utils::{mailbox_pda_seeds};
use hyperlane_arch_utils::interfaces::ReqPostDispatch;
use crate::error::{MerkleTreeHookError};
use crate::state::merkle_tree_hook::{InsertedIntoTreeEvent, MerkleTreeHook, MerkleTreeHookAccount};

/// Hook Post Dispatch.
///
/// Accounts:
/// 0. The merkle tree hook account.
/// 1. The payer and owner account.
/// 2. The mailbox pda account which needs to be a signer.
pub fn post_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqPostDispatch,
) -> ProgramResult {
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

    // Account 2: The mailbox PDA account.
    let mailbox_info = next_account_info(account_iter)?;

    let (mailbox_key, _) =
        Pubkey::find_program_address(mailbox_pda_seeds!(merkle_tree_hook.mailbox_id), program_id);

    assert_eq!(mailbox_info.key, &mailbox_key);

    // This verifies if the caller is indeed the mailbox program since only the mailbox program
    // can create a PDA signature with invoke_signed
    if !mailbox_info.is_signer {
        return Err(MerkleTreeHookError::UnauthorizedAccess.into());
    }

    let id = req.message.id();

    let index = merkle_tree_hook.merkle_tree.count() as u32;
    merkle_tree_hook.merkle_tree.insert(id.into());

    MerkleTreeHookAccount::from(merkle_tree_hook).store(merkle_tree_hook_info, false)?;

    sol_log_slice(&borsh::to_vec(&InsertedIntoTreeEvent {
        id,
        index,
    })?);

    msg!("Merkle Tree Hook post dispatch called");
    Ok(())
}