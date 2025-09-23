use arch_program::{
  account::AccountInfo,
  entrypoint::{ProgramResult},
  msg,
  program::{next_account_info, set_return_data},
  program_error::ProgramError,
  pubkey::Pubkey,
};
use crate::isms::types::Types;
use crate::utils::utils::{handle_bitcoin_transaction};
use borsh::{BorshDeserialize, BorshSerialize};

/// Counter program state stored in accounts
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct NoopIsmAccount {}

impl NoopIsmAccount {
  pub const SIZE: usize = 0;
  
  pub fn new() -> Self {
    Self {}
  }
}

/// Instructions that can be performed on the counter
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum NoopIsmInstruction {
  /// Initializes the program.
  Initialize(),
  /// Gets the ISM type.
  ModuleType(),
  /// Calls ISM verify.
  Verify(Verify),
}

/// Instruction data for the Verify instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct Verify {
  /// The local domain of the Mailbox.
  pub metadata: Vec<u8>,
  pub message: Vec<u8>,
}

/// Parameters for ism operations that require Bitcoin transactions
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct NoopIsmParams {
  /// The instruction to execute
  pub instruction: NoopIsmInstruction,
  /// Bitcoin transaction for fees
  pub tx_hex: Vec<u8>,
}

/// Main program entrypoint
pub fn process_instruction(
  program_id: &Pubkey,
  accounts: &[AccountInfo],
  instruction_data: &[u8],
) -> ProgramResult {
  // Parse instruction data
    let params: NoopIsmParams = borsh::from_slice(instruction_data)
      .map_err(|_| ProgramError::InvalidInstructionData)?;

  match params.instruction {
    NoopIsmInstruction::Initialize() => 
      initialize(program_id, accounts, &params.tx_hex),
    NoopIsmInstruction::ModuleType() => module_type(),
    NoopIsmInstruction::Verify(v) => verify(v.metadata, v.message)
  }
}

/// Initializes the NoopIsm.
///
/// Accounts:
/// 0. `[writable]` The noop ISM account.
fn initialize(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  tx_hex: &[u8],
) -> ProgramResult {
  let account_iter = &mut accounts.iter();

  // Account 0: The noop ism account.
  let noop_ism_account = next_account_info(account_iter)?;

  // Verify account permissions
  if !noop_ism_account.is_writable {
    return Err(ProgramError::InvalidAccountOwner.into());
  }

  if !noop_ism_account.is_signer {
    return Err(ProgramError::InvalidAccountOwner.into());
  }

  // Check if account is already initialized
  if noop_ism_account.data.borrow().len() >= NoopIsmAccount::SIZE {
    let existing_data = NoopIsmAccount::try_from_slice(&noop_ism_account.data.borrow());
    if existing_data.is_ok() {
      msg!("Mailbox account already initialized");
      return Err(ProgramError::AccountAlreadyInitialized.into());
    }
  }

  // Initialize counter account
  let noop_ism_data = NoopIsmAccount::new();
  
  // Ensure account has enough space
  if noop_ism_account.data.borrow().len() < NoopIsmAccount::SIZE {
    noop_ism_account.realloc(NoopIsmAccount::SIZE, true)?;
  }

  // Serialize and store data
  let serialized_data = borsh::to_vec(&noop_ism_data)
    .map_err(|_| ProgramError::InvalidAccountData)?;
  
  noop_ism_account.data.borrow_mut()[..serialized_data.len()]
    .copy_from_slice(&serialized_data);

  msg!("Noop ISM initialized");

  // Handle Bitcoin transaction
  handle_bitcoin_transaction(noop_ism_account, tx_hex)?;

  Ok(())
}

/// Gets the ISM module type.
fn module_type(
) -> ProgramResult {
  let bytes = borsh::to_vec(&Types::Null)
    .map_err(|err| ProgramError::BorshIoError(err.to_string()))?;
  set_return_data(&bytes[..]);
  Ok(())
}

/// Calls ISM verify
fn verify(
  _metadata: Vec<u8>,
  _message: Vec<u8>,
) -> ProgramResult {
  let bytes = borsh::to_vec(&true)
    .map_err(|err| ProgramError::BorshIoError(err.to_string()))?;
  set_return_data(&bytes[..]);
  Ok(())
}
