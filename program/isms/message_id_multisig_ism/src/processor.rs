use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::interfaces::{IsmInstruction};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::verify::{verify};

/// Instructions that can be performed on the Message Id Multisig Ism.
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MessageIdMultisigIsmInstruction {
    Create(ReqCreate),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if MessageIdMultisigIsmInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = MessageIdMultisigIsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            MessageIdMultisigIsmInstruction::Create(req) => create(program_id, accounts, req),
        }
    } else {
        let instruction = IsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            IsmInstruction::Verify(req) => verify(program_id, accounts, req),
        }
    }
}
