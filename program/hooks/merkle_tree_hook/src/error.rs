use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Merkle Tree Hook program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MerkleTreeHookError {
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
}

impl From<MerkleTreeHookError> for ProgramError {
    fn from(e: MerkleTreeHookError) -> Self {
        ProgramError::Custom(match e {
            MerkleTreeHookError::UnauthorizedAccess => 1001,
            MerkleTreeHookError::InvalidInstruction => 1002,
            MerkleTreeHookError::UninitializedAccount => 1003,
            MerkleTreeHookError::InvalidAccount => 1004,
            MerkleTreeHookError::InsufficientFees => 1005,
        })
    }
}