use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Merkle Tree Hook program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageIdMultisigIsmError {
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

impl From<MessageIdMultisigIsmError> for ProgramError {
    fn from(e: MessageIdMultisigIsmError) -> Self {
        ProgramError::Custom(match e {
            MessageIdMultisigIsmError::UnauthorizedAccess => 1001,
            MessageIdMultisigIsmError::InvalidInstruction => 1002,
            MessageIdMultisigIsmError::UninitializedAccount => 1003,
            MessageIdMultisigIsmError::InvalidAccount => 1004,
            MessageIdMultisigIsmError::InsufficientFees => 1005,
            MessageIdMultisigIsmError::VerifyNotAccepted => 1006,
        })
    }
}