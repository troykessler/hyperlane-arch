use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the ValidatorAnnounce program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidatorAnnounceError {
    /// Only the authority can perform this operation
    UnauthorizedAccess,
    /// Invalid instruction data
    InvalidInstruction,
    /// ValidatorAnnounce account not initialized
    UninitializedAccount,
    /// Invalid account provided
    InvalidAccount,
    /// Insufficient fees provided
    InsufficientFees,
    /// Destination domain does not match local domain
    InvalidDomain,
    /// Message version is invalid
    InvalidMessageVersion,
    /// Signer does not match the address
    InvalidSigner,
}

impl From<ValidatorAnnounceError> for ProgramError {
    fn from(e: ValidatorAnnounceError) -> Self {
        ProgramError::Custom(match e {
            ValidatorAnnounceError::UnauthorizedAccess => 1001,
            ValidatorAnnounceError::InvalidInstruction => 1002,
            ValidatorAnnounceError::UninitializedAccount => 1003,
            ValidatorAnnounceError::InvalidAccount => 1004,
            ValidatorAnnounceError::InsufficientFees => 1005,
            ValidatorAnnounceError::InvalidDomain => 1006,
            ValidatorAnnounceError::InvalidMessageVersion => 1007,
            ValidatorAnnounceError::InvalidSigner => 1008,
        })
    }
}