use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program_error::ProgramError,
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::instructions::initialize::{ReqInitialize, initialize};

/// Instructions that can be performed on the Mailbox
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
    /// Initializes the program.
    Initialize(ReqInitialize),
}

/// Parameters for Mailbox operations that require Bitcoin transactions
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct MailboxParams {
    /// The instruction to execute
    pub instruction: MailboxInstruction,
    /// Bitcoin transaction for fees
    pub tx_hex: Vec<u8>,
}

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
