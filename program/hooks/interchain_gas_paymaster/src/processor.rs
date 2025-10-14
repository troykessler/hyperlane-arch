use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::instructions::claim::{claim, ReqClaim};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::pay_for_gas::{pay_for_gas, ReqPayForGas};
use crate::instructions::set_beneficiary::{set_beneficiary, ReqSetBeneficiary};
use crate::instructions::set_destination_gas_configs::{set_destination_gas_configs, ReqSetDestinationGasConfigs};

/// Instructions that can be performed on the Interchain Gas Paymaster
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum InterchainGasPaymasterInstruction {
    Create(ReqCreate),
    SetBeneficiary(ReqSetBeneficiary),
    SetDestinationGasConfigs(ReqSetDestinationGasConfigs),
    PayForGas(ReqPayForGas),
    Claim(ReqClaim)
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = InterchainGasPaymasterInstruction::try_from_slice(instruction_data)?;

    match instruction {
        InterchainGasPaymasterInstruction::Create(req) => create(program_id, accounts, req),
        InterchainGasPaymasterInstruction::SetBeneficiary(req) => set_beneficiary(program_id, accounts, req),
        InterchainGasPaymasterInstruction::SetDestinationGasConfigs(req) => set_destination_gas_configs(program_id, accounts, req),
        InterchainGasPaymasterInstruction::PayForGas(req) => pay_for_gas(program_id, accounts, req),
        InterchainGasPaymasterInstruction::Claim(req) => claim(program_id, accounts, req),
    }
}
