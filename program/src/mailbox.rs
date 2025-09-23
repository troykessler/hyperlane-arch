use arch_program::entrypoint;
use arch_program::{
  account::AccountInfo,
  bitcoin::{self, absolute::LockTime, transaction::Version, Transaction},
  entrypoint::{ProgramResult},
  helper::add_state_transition,
  input_to_sign::InputToSign,
  msg,
  program::{next_account_info, set_transaction_to_sign},
  program_error::ProgramError,
  pubkey::Pubkey,
};
use crate::types::message::{Bytes32};
use borsh::{BorshDeserialize, BorshSerialize};

/// Counter program state stored in accounts
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MailboxAccount {
  local_domain: u32,
  nonce: u32,

  default_ism: Option<Pubkey>,
  default_hook: Option<Pubkey>,
  required_hook: Option<Pubkey>,

  // TODO: 
  // processed_messages: KeyValueStore<Bytes32, ()>,

  // latest dispatched message, used for auth in hooks
  latest_dispatched_message: Bytes32,

  // sequence for process, used for better indexing
  process_sequence: u32,
}

impl MailboxAccount {
  pub const SIZE: usize = 8 + 8 + 32 + 32 + 32 + 32 + 8; // u32 + u32 + pubkey + pubkey + pubkey + bytes32 + u32
  
  pub fn new(local_domain: u32) -> Self {
    Self {
      local_domain,
      nonce: 0,
      default_ism: None,
      default_hook: None,
      required_hook: None,
      latest_dispatched_message: Bytes32::zero(),
      process_sequence: 0,
    }
  }
}

/// Instructions that can be performed on the counter
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
  /// Initializes the program.
  Initialize(Initialize),
  /// Sets the default ISM.
  SetDefaultIsm(Pubkey),
  /// Sets the default Hook.
  SetDefaultHook(Pubkey),
  /// Sets the required Hook.
  SetRequiredHook(Pubkey),
}

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct Initialize {
  /// The local domain of the Mailbox.
  pub local_domain: u32,
}

/// Parameters for counter operations that require Bitcoin transactions
#[derive(BorshSerialize, BorshDeserialize, Debug)]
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
    MailboxInstruction::SetDefaultIsm(ism) => set_default_ism(program_id, accounts, ism, &params.tx_hex),
    MailboxInstruction::SetDefaultHook(hook) => set_default_hook(program_id, accounts, hook, &params.tx_hex),
    MailboxInstruction::SetRequiredHook(hook) => set_required_hook(program_id, accounts, hook, &params.tx_hex),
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

  // Initialize counter account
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

/// Sets the default ISM.
///
/// Accounts:
/// 0. `[writeable]` - The Mailbox account.
/// 1. `[signer]` - The owner of the Mailbox.
fn set_default_ism(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  ism: Pubkey,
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

  // Load and validate counter data
  let mut mailbox_data = MailboxAccount::try_from_slice(&mailbox_account.data.borrow())
    .map_err(|_| MailboxError::UninitializedAccount)?;

  // Update default ism
  mailbox_data.default_ism = Some(ism);

  // Serialize and store data
  let serialized_data = borsh::to_vec(&mailbox_data)
    .map_err(|_| ProgramError::InvalidAccountData)?;
  
  mailbox_account.data.borrow_mut()[..serialized_data.len()]
    .copy_from_slice(&serialized_data);

  msg!("Set default ISM on Mailbox");

  // Handle Bitcoin transaction
  handle_bitcoin_transaction(mailbox_account, tx_hex)?;

  Ok(())
}

/// Sets the default Hook.
///
/// Accounts:
/// 0. `[writeable]` - The Mailbox account.
/// 1. `[signer]` - The owner of the Mailbox.
fn set_default_hook(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  hook: Pubkey,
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

  // Load and validate counter data
  let mut mailbox_data = MailboxAccount::try_from_slice(&mailbox_account.data.borrow())
    .map_err(|_| MailboxError::UninitializedAccount)?;

  // Update default hook
  mailbox_data.default_hook = Some(hook);

  // Serialize and store data
  let serialized_data = borsh::to_vec(&mailbox_data)
    .map_err(|_| ProgramError::InvalidAccountData)?;
  
  mailbox_account.data.borrow_mut()[..serialized_data.len()]
    .copy_from_slice(&serialized_data);

  msg!("Set default Hook on Mailbox");

  // Handle Bitcoin transaction
  handle_bitcoin_transaction(mailbox_account, tx_hex)?;

  Ok(())
}

/// Sets the required hook.
///
/// Accounts:
/// 0. `[writeable]` - The Mailbox account.
/// 1. `[signer]` - The owner of the Mailbox.
fn set_required_hook(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  hook: Pubkey,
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

  // Load and validate counter data
  let mut mailbox_data = MailboxAccount::try_from_slice(&mailbox_account.data.borrow())
    .map_err(|_| MailboxError::UninitializedAccount)?;

  // Update required hook
  mailbox_data.required_hook = Some(hook);

  // Serialize and store data
  let serialized_data = borsh::to_vec(&mailbox_data)
    .map_err(|_| ProgramError::InvalidAccountData)?;
  
  mailbox_account.data.borrow_mut()[..serialized_data.len()]
    .copy_from_slice(&serialized_data);

  msg!("Set default ISM on Mailbox");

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
