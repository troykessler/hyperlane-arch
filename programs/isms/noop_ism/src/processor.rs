use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::interfaces::{IsmInstruction};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::verify::{verify};

/// Instructions that can be performed on the Noop Ism.
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum NoopIsmInstruction {
    Create(ReqCreate),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    // TODO: add module type getter and remove from state?
    if NoopIsmInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = NoopIsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            NoopIsmInstruction::Create(req) => create(program_id, accounts, req),
        }
    } else {
        let instruction = IsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            IsmInstruction::Verify(req) => verify(program_id, accounts, req),
        }
    }
}
