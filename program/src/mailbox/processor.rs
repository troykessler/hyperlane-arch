use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::mailbox::instructions::create::{ReqCreate, create};
use crate::mailbox::instructions::set_default_ism::{set_default_ism, ReqSetDefaultIsm};
use hyperlane_arch_utils::message::Bytes32;

/// Instructions that can be performed on the Mailbox
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
    Create {
        mailbox_id: Bytes32,
        local_domain: u32,
    },
    SetDefaultIsm {
        default_ism: Pubkey
    },
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = MailboxInstruction::try_from_slice(instruction_data)?;

    match instruction {
        MailboxInstruction::Create {mailbox_id, local_domain} => create(program_id, accounts, ReqCreate {  mailbox_id, local_domain }),
        MailboxInstruction::SetDefaultIsm {default_ism} => set_default_ism(program_id, accounts, ReqSetDefaultIsm {default_ism}),
    }
}
