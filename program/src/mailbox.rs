use arch_program::entrypoint;
use arch_program::{
  account::AccountInfo,
  entrypoint::{ProgramResult},
  msg,
  program::{next_account_info},
  program_error::ProgramError,
  pubkey::Pubkey,
};
use crate::utils::utils::{handle_bitcoin_transaction};
use borsh::{BorshDeserialize, BorshSerialize};

/// Mailbox program state stored in accounts
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MailboxAccount {
  pub local_domain: u32,
}

impl MailboxAccount {
  pub const SIZE: usize = 8;
  
  pub fn new(local_domain: u32) -> Self {
    Self {
      local_domain,
    }
  }
}

/// Instructions that can be performed on the Mailbox
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
  /// Initializes the program.
  Initialize(Initialize),
}

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct Initialize {
  /// The local domain of the Mailbox.
  pub local_domain: u32,
}

/// Parameters for Mailbox operations that require Bitcoin transactions
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct MailboxParams {
  /// The instruction to execute
  pub instruction: MailboxInstruction,
  /// Bitcoin transaction for fees
  pub tx_hex: Vec<u8>,
}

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
  program_id: &Pubkey,
  accounts: &[AccountInfo],
  instruction_data: &[u8],
) -> ProgramResult {
  // Parse instruction data
    let params: MailboxParams = borsh::from_slice(instruction_data)
      .map_err(|_| ProgramError::InvalidInstructionData)?;

  match params.instruction {
    MailboxInstruction::Initialize(init) => 
      initialize(program_id, accounts, init, &params.tx_hex),
  }
}

/// Initializes the Mailbox.
///
/// Accounts:
/// 0. `[writable]` The Mailbox account.
fn initialize(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  init: Initialize,
  tx_hex: &[u8],
) -> ProgramResult {
  let account_iter = &mut accounts.iter();

  // Account 0: The mailbox account.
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

  // Initialize Mailbox account
  let mailbox_data = MailboxAccount::new(init.local_domain);
  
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
