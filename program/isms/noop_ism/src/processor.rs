use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::interfaces::IsmInstruction;
use borsh::BorshDeserialize;
use crate::instructions::create::{create};
use crate::instructions::verify::{verify};

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = IsmInstruction::try_from_slice(instruction_data)?;

    match instruction {
        IsmInstruction::Create(req) => create(program_id, accounts, req),
        IsmInstruction::Verify(req) => verify(program_id, accounts, req),
    }
}
