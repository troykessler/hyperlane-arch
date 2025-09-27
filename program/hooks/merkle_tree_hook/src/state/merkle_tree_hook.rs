use arch_program::account::AccountInfo;
use arch_program::msg;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::merkle::MerkleTree;
use hyperlane_arch_utils::message::Bytes32;

pub type MerkleTreeHookAccount = AccountData<MerkleTreeHook>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct MerkleTreeHook {
    /// The id of the merkle tree hook.
    pub merkle_tree_hook_id: Bytes32,
    /// The merkle tree object.
    pub merkle_tree: Bytes32,
    /// The parent mailbox program.
    pub parent: Pubkey,
    /// The bump seed of the merkle tree hook PDA.
    pub bump: u8,
}

impl SizedData for MerkleTreeHook {
    fn size(&self) -> usize {
        // 32 byte merkle_tree_hook_id
        // 32 * 32 byte merkle tree
        // 32 byte parent
        // 1 byte bump seed
        32 + 32 + 32 + 1 // TODO: 1024 is incorrect, double for now
    }
}

/// PDA seeds for the Merkle Tree Hook account.
#[macro_export]
macro_rules! merkle_tree_hook_pda_seeds {
    ($merkle_tree_hook_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"merkle",
            b"-",
            b"tree",
            b"-",
            b"hook",
            b"-",
            $merkle_tree_hook_id.as_ref(),
        ]
    }};

    ($merkle_tree_hook_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"merkle",
            b"-",
            b"tree",
            b"-",
            b"hook",
            b"-",
            $merkle_tree_hook_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl MerkleTreeHook {
    /// Verifies that the given account is the canonical MerkleTreeHook PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        merkle_tree_hook_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let merkle_tree_hook = MerkleTreeHookAccount::fetch(&mut &merkle_tree_hook_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            merkle_tree_hook_pda_seeds!(merkle_tree_hook.merkle_tree_hook_id, merkle_tree_hook.bump),
            program_id,
        )?;
        msg!("deriving pda {:?} from id: {:?} bump: {:?} program_id: {:?}", merkle_tree_hook_account_info.key, merkle_tree_hook.merkle_tree_hook_id, merkle_tree_hook.bump, program_id);
        msg!("{} {}", merkle_tree_hook_account_info.key, expected_inbox_key);
        if merkle_tree_hook_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if merkle_tree_hook_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*merkle_tree_hook)
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct InsertedIntoTreeEvent {
    pub id: Bytes32,
    pub index: u32,
}
