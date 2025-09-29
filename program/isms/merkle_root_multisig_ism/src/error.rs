use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Merkle Tree Hook program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MerkleRootMultisigIsmError {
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

impl From<MerkleRootMultisigIsmError> for ProgramError {
    fn from(e: MerkleRootMultisigIsmError) -> Self {
        ProgramError::Custom(match e {
            MerkleRootMultisigIsmError::UnauthorizedAccess => 1001,
            MerkleRootMultisigIsmError::InvalidInstruction => 1002,
            MerkleRootMultisigIsmError::UninitializedAccount => 1003,
            MerkleRootMultisigIsmError::InvalidAccount => 1004,
            MerkleRootMultisigIsmError::InsufficientFees => 1005,
            MerkleRootMultisigIsmError::VerifyNotAccepted => 1006,
        })
    }
}