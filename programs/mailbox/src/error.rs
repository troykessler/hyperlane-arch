use arch_program::{
    program_error::ProgramError,
};

/// Custom errors for the Mailbox program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailboxError {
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
    /// Destination domain does not match local domain
    InvalidDomain,
    /// Message version is invalid
    InvalidMessageVersion,
    /// Required hook is not set
    RequiredHookNotSet,
}

impl From<MailboxError> for ProgramError {
    fn from(e: MailboxError) -> Self {
        ProgramError::Custom(match e {
            MailboxError::UnauthorizedAccess => 1001,
            MailboxError::InvalidInstruction => 1002,
            MailboxError::UninitializedAccount => 1003,
            MailboxError::InvalidAccount => 1004,
            MailboxError::InsufficientFees => 1005,
            MailboxError::InvalidDomain => 1006,
            MailboxError::InvalidMessageVersion => 1007,
            MailboxError::RequiredHookNotSet => 1008,
        })
    }
}