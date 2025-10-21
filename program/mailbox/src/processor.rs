use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::ownership::OwnershipInstruction;
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::renounce_ownership::{renounce_ownership};
use crate::instructions::set_default_ism::{set_default_ism, ReqSetDefaultIsm};
use crate::instructions::set_default_hook::{set_default_hook, ReqSetDefaultHook};
use crate::instructions::set_required_hook::{set_required_hook, ReqSetRequiredHook};
use crate::instructions::dispatch::{dispatch, ReqDispatch};
use crate::instructions::process::{process, ReqProcess};
use crate::instructions::quote_dispatch::{quote_dispatch, ReqQuoteDispatch};
use crate::instructions::transfer_ownership::transfer_ownership;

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
    if MailboxInstruction::try_from_slice(instruction_data).is_ok() {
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
    } else {
        let instruction = OwnershipInstruction::try_from_slice(instruction_data)?;

        match instruction {
            OwnershipInstruction::TransferOwnership(req) => transfer_ownership(program_id, accounts, req),
            OwnershipInstruction::RenounceOwnership(req) => renounce_ownership(program_id, accounts, req)
        }
    }
}
