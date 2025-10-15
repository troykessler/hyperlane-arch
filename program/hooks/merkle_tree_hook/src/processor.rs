use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::interfaces::HookInstruction;
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::post_dispatch::{post_dispatch};
use crate::instructions::quote_dispatch::quote_dispatch;

/// Instructions that can be performed on the Merkle Tree Hook
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MerkleTreeHookInstruction {
    Create(ReqCreate),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if MerkleTreeHookInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = MerkleTreeHookInstruction::try_from_slice(instruction_data)?;

        match instruction {
            MerkleTreeHookInstruction::Create(req) => create(program_id, accounts, req),
        }
    } else {
        let instruction = HookInstruction::try_from_slice(instruction_data)?;

        match instruction {
            HookInstruction::PostDispatch(req) => post_dispatch(program_id, accounts, req),
            HookInstruction::QuoteDispatch(req) => quote_dispatch(program_id, accounts, req),
        }
    }
}
