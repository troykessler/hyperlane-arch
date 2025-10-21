use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Merkle Tree Hook program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoutingIsmError {
    /// Only the authority can perform this operation
    UnauthorizedAccess,
    /// Invalid instruction data
    InvalidInstruction,
    /// Mailbox account not initialized
    UninitializedAccount,
    /// Invalid account provided
    InvalidAccount,
    /// Insufficient fees provided
    InsufficientFees,
    /// Verify not accepted
    VerifyNotAccepted,
}

impl From<RoutingIsmError> for ProgramError {
    fn from(e: RoutingIsmError) -> Self {
        ProgramError::Custom(match e {
            RoutingIsmError::UnauthorizedAccess => 1001,
            RoutingIsmError::InvalidInstruction => 1002,
            RoutingIsmError::UninitializedAccount => 1003,
            RoutingIsmError::InvalidAccount => 1004,
            RoutingIsmError::InsufficientFees => 1005,
            RoutingIsmError::VerifyNotAccepted => 1006,
        })
    }
}