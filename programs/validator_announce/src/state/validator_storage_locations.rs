use arch_program::account::AccountInfo;
use arch_program::{msg, system_instruction};
use arch_program::program::invoke;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::message::Bytes32;
use crate::validator_announce_pda_seeds;

const MAX_STORAGE_LOCATION_SIZE: usize = u8::MAX as usize;
const MAX_STORAGE_LOCATIONS: usize = 1_000;

pub struct ValidatorStorageLocations<'a> {
    account_info: AccountInfo<'a>
}

impl ValidatorStorageLocations<'_> {
    fn get_validator_announce_id(&self) -> Bytes32 {
        let validator_announce_id: [u8; 32] = self.account_info.data.borrow()[0..32].try_into().unwrap();
        Bytes32::from(validator_announce_id)
    }

    fn set_validator_announce_id(&self, validator_announce_id: Bytes32) {
        self.account_info.data.borrow_mut()[0..32].copy_from_slice(validator_announce_id.as_ref());
    }

    fn get_validator_address(&self) -> EthAddress {
        let validator_address: [u8; 20] = self.account_info.data.borrow()[32..52].try_into().unwrap();
        EthAddress::from(validator_address)
    }

    fn set_validator_address(&self, validator_address: EthAddress) {
        self.account_info.data.borrow_mut()[32..52].copy_from_slice(validator_address.as_ref());
    }

    fn get_bump(&self) -> u8 {
        self.account_info.data.borrow()[52]
    }

    fn set_bump(&self, bump: u8) {
        self.account_info.data.borrow_mut()[52..53].copy_from_slice(&[bump]);
    }

    fn get_storage_locations_length(&self) -> u32 {
        u32::from_le_bytes(self.account_info.data.borrow()[53..57].try_into().unwrap())
    }

    fn increment_storage_locations_length(&self) {
        let new_length = self.get_storage_locations_length() + 1;
        self.account_info.data.borrow_mut()[53..57].copy_from_slice(new_length.to_le_bytes().as_ref());
    }
    
    pub fn init(&self, validator_announce_id: Bytes32, validator_address: EthAddress, bump: u8) {
        self.set_validator_announce_id(validator_announce_id);
        self.set_validator_address(validator_address);
        self.set_bump(bump);
    }

    pub fn push_storage_location(&self, storage_location: String) -> Result<(), ProgramError> {
        let offset: usize = 57 + (self.get_storage_locations_length() as usize * (MAX_STORAGE_LOCATION_SIZE+1));
        self.account_info.data.borrow_mut()[offset..offset + 256].copy_from_slice(storage_location.as_ref());

        Ok(())
    }

    /// Verifies that the given account is the canonical ValidatorStorageLocations PDA
    pub fn verify_account(
        &self,
        program_id: &Pubkey,
    ) -> Result<(), ProgramError> {
        let expected_inbox_key = Pubkey::create_program_address(
            validator_announce_pda_seeds!(self.get_validator_announce_id(), self.get_bump()),
            program_id,
        )?;
        if self.account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if self.account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(())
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
