use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::post_dispatch::{post_dispatch, ReqPostDispatch};

/// Instructions that can be performed on the Merkle Tree Hook
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum MerkleTreeHookInstruction {
    Create(ReqCreate),
    PostDispatch(ReqPostDispatch),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = MerkleTreeHookInstruction::try_from_slice(instruction_data)?;

    match instruction {
        MerkleTreeHookInstruction::Create(req) => create(program_id, accounts, req),
        MerkleTreeHookInstruction::PostDispatch(req) => post_dispatch(program_id, accounts, req),
    }
}
