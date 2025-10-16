use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::set_default_ism::{set_default_ism, ReqSetDefaultIsm};
use crate::instructions::set_default_hook::{set_default_hook, ReqSetDefaultHook};
use crate::instructions::set_required_hook::{set_required_hook, ReqSetRequiredHook};
use crate::instructions::dispatch::{dispatch, ReqDispatch};
use crate::instructions::process::{process, ReqProcess};
use crate::instructions::quote_dispatch::{quote_dispatch, ReqQuoteDispatch};

/// Instructions that can be performed on the Mailbox
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MailboxInstruction {
    Create(ReqCreate),
    SetDefaultIsm(ReqSetDefaultIsm),
    SetDefaultHook(ReqSetDefaultHook),
    SetRequiredHook(ReqSetRequiredHook),
    Dispatch(ReqDispatch),
    Process(ReqProcess),
    QuoteDispatch(ReqQuoteDispatch)
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = MailboxInstruction::try_from_slice(instruction_data)?;

    match instruction {
        MailboxInstruction::Create(req) => create(program_id, accounts, req),
        MailboxInstruction::SetDefaultIsm(req) => set_default_ism(program_id, accounts, req),
        MailboxInstruction::SetDefaultHook(req) => set_default_hook(program_id, accounts, req),
        MailboxInstruction::SetRequiredHook(req) => set_required_hook(program_id, accounts, req),
        MailboxInstruction::Dispatch(req) => dispatch(program_id, accounts, req),
        MailboxInstruction::Process(req) => process(program_id, accounts, req),
        MailboxInstruction::QuoteDispatch(req) => quote_dispatch(program_id, accounts, req),
    }
}
