use arch_program::{
    account::AccountInfo,
    bitcoin::{self, absolute::LockTime, transaction::Version, Transaction},
    entrypoint,
    helper::add_state_transition,
    input_to_sign::InputToSign,
    msg,
    program::{next_account_info, set_transaction_to_sign},
    program_error::ProgramError,
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};

/// Counter program state stored in accounts
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MailboxAccount {
    local_domain: u32,
    nonce: u32,
    process_sequence: u32,
}

impl MailboxAccount {
    pub const SIZE: usize = 24; // u32 + u32 + u32
    
    pub fn new(local_domain: u32) -> Self {
        Self {
            local_domain,
            nonce: 0,
            process_sequence: 0,
        }
    }
}

/// Instructions that can be performed on the counter
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub enum MailboxInstruction {
    /// Initialize a new mailbox
    /// Accounts:
    /// 0. [writable, signer] owner account
    Initialize { local_domain: u32 },
}

/// Parameters for counter operations that require Bitcoin transactions
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct MailboxParams {
    /// The instruction to execute
    pub instruction: MailboxInstruction,
    /// Bitcoin transaction for fees
    pub tx_hex: Vec<u8>,
}

/// Custom errors for the counter program
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailboxError {
    /// Only the authority can perform this operation
    UnauthorizedAccess,
    /// Invalid instruction data
    InvalidInstruction,
    /// Counter account not initialized
    UninitializedAccount,
    /// Invalid account provided
    InvalidAccount,
    /// Insufficient fees provided
    InsufficientFees,
}

impl From<MailboxError> for ProgramError {
    fn from(e: MailboxError) -> Self {
        ProgramError::Custom(match e {
            MailboxError::UnauthorizedAccess => 1001,
            MailboxError::InvalidInstruction => 1002,
            MailboxError::UninitializedAccount => 1003,
            MailboxError::InvalidAccount => 1004,
            MailboxError::InsufficientFees => 1005,
        })
    }
}

// Register program entrypoint
entrypoint!(process_instruction);

/// Main program entrypoint
pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> Result<(), ProgramError> {
    msg!("Counter program invoked");

    // Parse instruction data
    let params: MailboxParams = borsh::from_slice(instruction_data)
        .map_err(|_| MailboxError::InvalidInstruction)?;

    msg!("Processing instruction: {:?}", params.instruction);

    // Dispatch to appropriate handler
    match params.instruction {
        MailboxInstruction::Initialize {local_domain} => {
            process_initialize(accounts, local_domain, &params.tx_hex)
        }
    }
}

/// Initialize a new counter account
fn process_initialize(
    accounts: &[AccountInfo],
    local_domain: u32,
    tx_hex: &[u8],
) -> Result<(), ProgramError> {
    let account_iter = &mut accounts.iter();
    let mailbox_account = next_account_info(account_iter)?;

    // Verify account permissions
    if !mailbox_account.is_writable {
        return Err(MailboxError::InvalidAccount.into());
    }

    if !mailbox_account.is_signer {
        return Err(MailboxError::UnauthorizedAccess.into());
    }

    // Check if account is already initialized
    if mailbox_account.data.borrow().len() >= MailboxAccount::SIZE {
        let existing_data = MailboxAccount::try_from_slice(&mailbox_account.data.borrow());
        if existing_data.is_ok() {
            msg!("Mailbox account already initialized");
            return Err(MailboxError::InvalidAccount.into());
        }
    }

    // Initialize counter account
    let mailbox_data = MailboxAccount::new(local_domain);
    
    // Ensure account has enough space
    if mailbox_account.data.borrow().len() < MailboxAccount::SIZE {
        mailbox_account.realloc(MailboxAccount::SIZE, true)?;
    }

    // Serialize and store data
    let serialized_data = borsh::to_vec(&mailbox_data)
        .map_err(|_| ProgramError::InvalidAccountData)?;
    
    mailbox_account.data.borrow_mut()[..serialized_data.len()]
        .copy_from_slice(&serialized_data);

    msg!("Mailbox initialized with local domain: {}", mailbox_data.local_domain);

    // Handle Bitcoin transaction
    handle_bitcoin_transaction(mailbox_account, tx_hex)?;

    Ok(())
}

/// Handle Bitcoin transaction for state changes
fn handle_bitcoin_transaction(
    account: &AccountInfo,
    tx_hex: &[u8],
) -> Result<(), ProgramError> {
    if tx_hex.is_empty() {
        return Err(MailboxError::InsufficientFees.into());
    }

    // Deserialize the fee transaction
    let fees_tx: Transaction = bitcoin::consensus::deserialize(tx_hex)
        .map_err(|_| MailboxError::InsufficientFees)?;

    msg!("Processing Bitcoin transaction with {} inputs", fees_tx.input.len());

    // Create state transition transaction
    let mut tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![],
        output: vec![],
    };

    // Add state transition for our account
    let result = add_state_transition(&mut tx, account);
    if !result.is_ok() {
        msg!("Add state transition failed");
        return Err(MailboxError::InvalidAccount.into());
    }
    
    // Add fee input
    if !fees_tx.input.is_empty() {
        tx.input.push(fees_tx.input[0].clone());
    }

    msg!("Submitting transaction for signing");
    set_transaction_to_sign(&[account.clone()], &tx, &[InputToSign {
        index: 0,
        signer: account.key.clone(),
    }])?;

    Ok(())
}
