use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;

pub type NoopIsmAccount = AccountData<NoopIsm>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct NoopIsm {
    /// The id of the message id multisig ism.
    pub noop_ism_id: Bytes32,
    /// The type of ISM.
    pub module_type: IsmTypes,
    /// The bump seed of the message id multisig ism PDA.
    pub bump: u8,
}

impl SizedData for NoopIsm {
    fn size(&self) -> usize {
        // 32 byte noop_ism_id
        // 8 byte module_type
        // 1 byte bump seed
        32 + 8 + 1
    }
}

/// PDA seeds for the Noop ISM account.
#[macro_export]
macro_rules! noop_ism_pda_seeds {
    ($noop_ism_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"noop",
            b"-",
            b"ism",
            b"-",
            $noop_ism_id.as_ref(),
        ]
    }};

    ($noop_ism_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"noop",
            b"-",
            b"ism",
            b"-",
            $noop_ism_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl NoopIsm {
    /// Verifies that the given account is the canonical NoopIsm PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        noop_ism_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let noop_ism = NoopIsmAccount::fetch(&mut &noop_ism_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            noop_ism_pda_seeds!(noop_ism.noop_ism_id, noop_ism.bump),
            program_id,
        )?;
        if noop_ism_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if noop_ism_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*noop_ism)
    }
}
