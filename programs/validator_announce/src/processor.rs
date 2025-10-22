use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::announce::{announce, ReqAnnounce};
use crate::instructions::create::{ReqCreate, create};

/// Instructions that can be performed on the ValidatorAnnounce
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum ValidatorAnnounceInstruction {
    Create(ReqCreate),
    Announce(ReqAnnounce),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = ValidatorAnnounceInstruction::try_from_slice(instruction_data)?;

    match instruction {
        ValidatorAnnounceInstruction::Create(req) => create(program_id, accounts, req),
        ValidatorAnnounceInstruction::Announce(req) => announce(program_id, accounts, req),
    }
}
