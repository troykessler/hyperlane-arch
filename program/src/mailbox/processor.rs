use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::instructions::initialize::{ReqInitialize, initialize};
use crate::mailbox::instructions::set_default_ism::{set_default_ism, ReqSetDefaultIsm};

/// Instructions that can be performed on the Mailbox
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
    Initialize(ReqInitialize),
    SetDefaultIsm(ReqSetDefaultIsm),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = MailboxInstruction::try_from_slice(instruction_data)?;

    match instruction {
        MailboxInstruction::Initialize(data) => initialize(program_id, accounts, data),
        MailboxInstruction::SetDefaultIsm(data) => set_default_ism(program_id, accounts, data),
    }
}
