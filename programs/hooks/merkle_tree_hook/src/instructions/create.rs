use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MerkleTreeHookError};
use crate::state::merkle_tree_hook::{MerkleTreeHook, MerkleTreeHookAccount};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::{hook_pda_seeds, mailbox_pda_seeds};
use hyperlane_arch_utils::types::HookTypes;
use hyperlane_arch_utils::merkle::MerkleTree;
use hyperlane_arch_utils::message::Bytes32;

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the merkle tree hook
    pub merkle_tree_hook_id: Bytes32,
    /// The parent mailbox id.
    pub mailbox_id: Bytes32,
    /// The parent mailbox program id.
    pub mailbox_program_id: Pubkey,
}

/// Creates a Merkle Tree Hook.
///
/// Accounts:
/// 0. The merkle tree hook account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let merkle_tree_hook_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MerkleTreeHookError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MerkleTreeHookError::UnauthorizedAccess.into());
    }

    let (merkle_tree_hook_key, merkle_tree_hook_bump) =
        Pubkey::find_program_address(hook_pda_seeds!(req.merkle_tree_hook_id), program_id);

    assert!(merkle_tree_hook_info.key.eq(&merkle_tree_hook_key));

    if is_pda_account_initialized(merkle_tree_hook_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let (_, mailbox_bump) = Pubkey::find_program_address(mailbox_pda_seeds!(req.mailbox_id), &req.mailbox_program_id);

    let merkle_tree_hook_account = MerkleTreeHookAccount::from(MerkleTreeHook {
        merkle_tree_hook_id: req.merkle_tree_hook_id,
        merkle_tree: MerkleTree::default(),
        hook_type: HookTypes::MERKLETREE,

        mailbox_id: req.mailbox_id,
        mailbox_bump,
        mailbox_program_id: req.mailbox_program_id,

        bump: merkle_tree_hook_bump,
    });

    create_pda_account(
        payer_info,
        merkle_tree_hook_account.size(),
        program_id,
        system_program_info,
        merkle_tree_hook_info,
        hook_pda_seeds!(req.merkle_tree_hook_id, merkle_tree_hook_bump),
    )?;

    merkle_tree_hook_account.store(merkle_tree_hook_info, false)?;

    msg!("Merkle Tree Hook {} initialized", merkle_tree_hook_info.key.to_string());
    Ok(())
}