use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;

pub type ValidatorAnnounceAccount = AccountData<ValidatorAnnounce>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ValidatorAnnounce {
    /// The id of the validator_announce.
    pub validator_announce_id: Bytes32,

    /// The id of the mailbox.
    pub mailbox_id: Bytes32,
    /// The local domain of the mailbox.
    pub local_domain: u32,

    /// The bump seed of the ValidatorAnnounce PDA.
    pub bump: u8,
}

impl SizedData for ValidatorAnnounce {
    fn size(&self) -> usize {
        // 32 byte validator_announce_id
        // 32 byte mailbox_id
        // 4 byte local_domain
        // 1 byte bump seed
        32 + 32 + 4 + 1
    }
}

/// PDA seeds for the ValidatorAnnounce account.
#[macro_export]
macro_rules! validator_announce_pda_seeds {
    ($validator_announce_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"validator",
            b"-",
            b"announce",
            b"-",
            $validator_announce_id.as_ref(),
        ]
    }};

    ($validator_announce_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"validator",
            b"-",
            b"announce",
            b"-",
            $validator_announce_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl ValidatorAnnounce {
    /// Verifies that the given account is the canonical ValidatorAnnounce PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        validator_announce_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let validator_announce = ValidatorAnnounceAccount::fetch(&mut &validator_announce_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            validator_announce_pda_seeds!(validator_announce.validator_announce_id, validator_announce.bump),
            program_id,
        )?;
        if validator_announce_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if validator_announce_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*validator_announce)
    }

    /// Verifies that the given account is still uninitialized.
    pub fn verify_account_uninitialized(
        validator_storage_locations_account_info: &AccountInfo<'_>,
    ) -> Result<bool, ProgramError> {
        if validator_storage_locations_account_info.data_is_empty() && validator_storage_locations_account_info.owner == &Pubkey::system_program() {
            return Ok(true);
        }
        Ok(false)
    }
}
