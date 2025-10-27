use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Interchain Gas Paymaster program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterchainGasPaymasterError {
    /// Only the authority can perform this operation
    UnauthorizedAccess,
    /// Invalid instruction data
    InvalidInstruction,
    /// Mailbox account not initialized
    UninitializedAccount,
    /// Invalid account provided
    InvalidAccount,
    /// Insufficient gas payment provided
    InsufficientGasPayment,
    /// Domain ID not found
    DomainIdNotFound,
}

impl From<InterchainGasPaymasterError> for ProgramError {
    fn from(e: InterchainGasPaymasterError) -> Self {
        ProgramError::Custom(match e {
            InterchainGasPaymasterError::UnauthorizedAccess => 1001,
            InterchainGasPaymasterError::InvalidInstruction => 1002,
            InterchainGasPaymasterError::UninitializedAccount => 1003,
            InterchainGasPaymasterError::InvalidAccount => 1004,
            InterchainGasPaymasterError::InsufficientGasPayment => 1005,
            InterchainGasPaymasterError::DomainIdNotFound => 1006,
        })
    }
}