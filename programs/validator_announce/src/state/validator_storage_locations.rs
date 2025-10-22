use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::message::Bytes32;
pub type ValidatorStorageLocationsAccount = AccountData<ValidatorStorageLocations>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ValidatorStorageLocations {
    /// The id of the validator announcement.
    pub validator_announce_id: Bytes32,
    /// The address of the validator.
    pub validator_address: EthAddress,
    
    /// The storage locations of the validator.
    pub storage_locations: Vec<String>,

    /// The bump seed of the ValidatorStorageLocations PDA.
    pub bump: u8,
}

impl SizedData for ValidatorStorageLocations {
    fn size(&self) -> usize {
        // 32 byte validator_announce_id
        // 32 byte validator_address
        // 1 byte bump seed
        // 4 byte len of storage_locations
        // for each storage location:
        //   4 byte len of the storage location
        //   len bytes of the storage location
        32 + 32 + 1 + 4
            + self
            .storage_locations
            .iter()
            .map(|s| ValidatorStorageLocations::size_increase_for_new_storage_location(s))
            .sum::<usize>()
    }
}

impl ValidatorStorageLocations {
    /// An O(1) method for determining how much to increase the size of the
    /// account data by when adding a new storage location.
    /// Only intended to be used for subsequent announcements for a validator,
    /// not the first announcement.
    pub fn size_increase_for_new_storage_location(new_storage_location: &str) -> usize {
        // The only difference in the account is the new storage location, which is Borsh-serialized
        // as the u32 length of the string + the Vec<u8> it is serialized into.
        // See https://borsh.io/ for details.
        4 + new_storage_location.len()
    }
}

/// PDA seeds for the ValidatorStorageLocations account.
#[macro_export]
macro_rules! validator_storage_locations_pda_seeds {
    ($validator_announce_id:expr, $validator_address:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"validator",
            b"-",
            b"storage",
            b"-",
            b"locations",
            b"-",
            $validator_announce_id.as_ref(),
            $validator_address.as_ref(),
        ]
    }};

    ($validator_announce_id:expr, $validator_address:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"validator",
            b"-",
            b"storage",
            b"-",
            b"locations",
            b"-",
            $validator_announce_id.as_ref(),
            $validator_address.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl ValidatorStorageLocations {
    /// Verifies that the given account is the canonical ValidatorStorageLocations PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        validator_storage_locations_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let validator_storage_locations = ValidatorStorageLocationsAccount::fetch(&mut &validator_storage_locations_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            validator_storage_locations_pda_seeds!(validator_storage_locations.validator_announce_id, validator_storage_locations.validator_address, validator_storage_locations.bump),
            program_id,
        )?;
        if validator_storage_locations_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if validator_storage_locations_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*validator_storage_locations)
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
