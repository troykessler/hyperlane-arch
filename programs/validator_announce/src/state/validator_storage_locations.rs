use arch_program::program_error::ProgramError;
use hyperlane_arch_utils::accounts::{SizedData};
use bytemuck::{Pod, Zeroable};

const MAX_STORAGE_LOCATION_SIZE: usize = 256;
const MAX_STORAGE_LOCATIONS: usize = 1_000;

#[repr(C, align(32))]
#[derive(Debug, Clone, PartialEq, Copy, Pod, Zeroable)]
pub struct ValidatorStorageLocations {
    /// The id of the validator announcement.
    pub validator_announce_id: [u8; 32],
    /// The address of the validator.
    pub validator_address: [u8; 20],
    pub p0: [u8; 12],

    /// The bump seed of the ValidatorStorageLocations PDA.
    pub bump: u8,
    pub p1: [u8; 31],

    pub storage_locations_len: u32,
    pub p2: [u8; 28],

    pub storage_locations: [[u8; MAX_STORAGE_LOCATION_SIZE]; MAX_STORAGE_LOCATIONS],
}

impl ValidatorStorageLocations {
    pub fn deserialize(input: &[u8]) -> Result<Self, ProgramError> {
        if input.len() < size_of::<Self>() {
            return Err(ProgramError::AccountDataTooSmall);
        }
        // Safety: byte slice length is checked and layout is repr(C)
        let ptr = input.as_ptr() as *const ValidatorStorageLocations;
        unsafe { Ok(*ptr) }
    }

    pub fn serialize(&self, output: &mut [u8]) -> Result<(), ProgramError> {
        if output.len() < size_of::<Self>() {
            return Err(ProgramError::AccountDataTooSmall);
        }
        // Safety: output slice len checked
        let ptr = output.as_mut_ptr() as *mut ValidatorStorageLocations;
        unsafe {
            *ptr = *self;
        }
        Ok(())
    }

    pub fn add_storage_location(&mut self, storage_location: String) {
        self.storage_locations[self.storage_locations_len as usize] = storage_location.as_bytes().try_into().unwrap();
        self.storage_locations_len += 1;
    }
}

impl SizedData for ValidatorStorageLocations {
    fn size(&self) -> usize {
        // 32 byte validator_announce_id
        // 32 byte validator_address
        // 32 byte bump seed
        // 32 byte len of storage_locations
        // for each storage location:
        //   256 * len of storage location
        32 + 32 + 32 + 32 + self.storage_locations_len as usize * MAX_STORAGE_LOCATION_SIZE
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
