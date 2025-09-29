use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::verify::{verify, ReqVerify};

/// Instructions that can be performed on the Merkle Tree Hook
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MessageIdMultisigIsmInstruction {
    Create(ReqCreate),
    Verify(ReqVerify),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = MessageIdMultisigIsmInstruction::try_from_slice(instruction_data)?;

    match instruction {
        MessageIdMultisigIsmInstruction::Create(req) => create(program_id, accounts, req),
        MessageIdMultisigIsmInstruction::Verify(req) => verify(program_id, accounts, req),
    }
}
