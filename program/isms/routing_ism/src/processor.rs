use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::interfaces::{IsmInstruction};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::remove_route::{remove_route, ReqRemoveRoute};
use crate::instructions::set_route::{set_route, ReqSetRoute};
use crate::instructions::verify::{verify};

/// Instructions that can be performed on the Routing Ism.
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum RoutingIsmInstruction {
    Create(ReqCreate),
    SetRoute(ReqSetRoute),
    RemoveRoute(ReqRemoveRoute),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if RoutingIsmInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = RoutingIsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            RoutingIsmInstruction::Create(req) => create(program_id, accounts, req),
            RoutingIsmInstruction::SetRoute(req) => set_route(program_id, accounts, req),
            RoutingIsmInstruction::RemoveRoute(req) => remove_route(program_id, accounts, req),
        }
    } else {
        let instruction = IsmInstruction::try_from_slice(instruction_data)?;

        match instruction {
            IsmInstruction::Verify(req) => verify(program_id, accounts, req),
        }
    }
}
