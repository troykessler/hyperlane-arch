use arch_program::{
  account::AccountInfo,
  bitcoin::{self, absolute::LockTime, transaction::Version, Transaction},
  helper::add_state_transition,
  input_to_sign::InputToSign,
  msg,
  program::{set_transaction_to_sign},
  program_error::ProgramError,
};

/// Handle Bitcoin transaction for state changes
pub fn handle_bitcoin_transaction(
  account: &AccountInfo,
  tx_hex: &[u8],
) -> Result<(), ProgramError> {
  if tx_hex.is_empty() {
    return Err(ProgramError::InsufficientFunds.into());
  }

  // Deserialize the fee transaction
  let fees_tx: Transaction = bitcoin::consensus::deserialize(tx_hex)
    .map_err(|_| ProgramError::FromHexError)?;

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
    return Err(ProgramError::InvalidStateTransition("Add state transition failed".to_string()).into());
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