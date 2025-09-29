use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;

pub type MerkleRootMultisigIsmAccount = AccountData<MerkleRootMultisigIsm>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct MerkleRootMultisigIsm {
    /// The id of the merkle root multisig ism.
    pub merkle_root_multisig_ism_id: Bytes32,
    /// The validators of the multisig.
    pub validators: Vec<EthAddress>,
    /// The threshold of the multisig.
    pub threshold: usize,
    /// The type of ISM.
    pub module_type: IsmTypes,
    /// The bump seed of the merkle root multisig ism PDA.
    pub bump: u8,
}

impl SizedData for MerkleRootMultisigIsm {
    fn size(&self) -> usize {
        // 32 byte merkle_root_multisig_ism_id
        // 4 + (space(T) * amount) validators
        // 8 byte threshold
        // 8 byte module_type
        // 1 byte bump seed
        32 + 4 + (20 * self.validators.len()) + 8 + 8 + 1
    }
}

/// PDA seeds for the merkle root multisig ism account.
#[macro_export]
macro_rules! merkle_root_multisig_ism_pda_seeds {
    ($merkle_root_multisig_ism_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"merkle",
            b"-",
            b"root",
            b"-",
            b"multisig",
            b"-",
            b"ism",
            b"-",
            $merkle_root_multisig_ism_id.as_ref(),
        ]
    }};

    ($merkle_root_multisig_ism_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"merkle",
            b"-",
            b"root",
            b"-",
            b"multisig",
            b"-",
            b"ism",
            b"-",
            $merkle_root_multisig_ism_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl MerkleRootMultisigIsm {
    /// Verifies that the given account is the canonical MerkleRootMultisigIsm PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        merkle_root_multisig_ism_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let merkle_root_multisig_ism = MerkleRootMultisigIsmAccount::fetch(&mut &merkle_root_multisig_ism_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            merkle_root_multisig_ism_pda_seeds!(merkle_root_multisig_ism.merkle_root_multisig_ism_id, merkle_root_multisig_ism.bump),
            program_id,
        )?;
        if merkle_root_multisig_ism_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if merkle_root_multisig_ism_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*merkle_root_multisig_ism)
    }
}
