use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Merkle Tree Hook program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoopIsmError {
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
    /// Invalid message
    InvalidMessage,
}

impl From<NoopIsmError> for ProgramError {
    fn from(e: NoopIsmError) -> Self {
        ProgramError::Custom(match e {
            NoopIsmError::UnauthorizedAccess => 1001,
            NoopIsmError::InvalidInstruction => 1002,
            NoopIsmError::UninitializedAccount => 1003,
            NoopIsmError::InvalidAccount => 1004,
            NoopIsmError::InsufficientFees => 1005,
            NoopIsmError::VerifyNotAccepted => 1006,
            NoopIsmError::InvalidMessage => 1007,
        })
    }
}