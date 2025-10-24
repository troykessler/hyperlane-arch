use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::interfaces::HookInstruction;
use hyperlane_arch_utils::ownership::OwnershipInstruction;
use crate::instructions::claim::{claim, ReqClaim};
use crate::instructions::create::{ReqCreate, create};
use crate::instructions::pay_for_gas::{pay_for_gas, ReqPayForGas};
use crate::instructions::post_dispatch::post_dispatch;
use crate::instructions::quote_dispatch::quote_dispatch;
use crate::instructions::remove_destination_gas_configs::{remove_destination_gas_configs, ReqRemoveDestinationGasConfigs};
use crate::instructions::renounce_ownership::renounce_ownership;
use crate::instructions::set_beneficiary::{set_beneficiary, ReqSetBeneficiary};
use crate::instructions::set_destination_gas_configs::{set_destination_gas_configs, ReqSetDestinationGasConfigs};
use crate::instructions::transfer_ownership::transfer_ownership;

/// Instructions that can be performed on the Interchain Gas Paymaster
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum InterchainGasPaymasterInstruction {
    Create(ReqCreate),
    SetBeneficiary(ReqSetBeneficiary),
    SetDestinationGasConfigs(ReqSetDestinationGasConfigs),
    RemoveDestinationGasConfigs(ReqRemoveDestinationGasConfigs),
    PayForGas(ReqPayForGas),
    Claim(ReqClaim)
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    if InterchainGasPaymasterInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = InterchainGasPaymasterInstruction::try_from_slice(instruction_data)?;

        match instruction {
            InterchainGasPaymasterInstruction::Create(req) => create(program_id, accounts, req),
            InterchainGasPaymasterInstruction::SetBeneficiary(req) => set_beneficiary(program_id, accounts, req),
            InterchainGasPaymasterInstruction::SetDestinationGasConfigs(req) => set_destination_gas_configs(program_id, accounts, req),
            InterchainGasPaymasterInstruction::RemoveDestinationGasConfigs(req) => remove_destination_gas_configs(program_id, accounts, req),
            InterchainGasPaymasterInstruction::PayForGas(req) => pay_for_gas(program_id, accounts, req),
            InterchainGasPaymasterInstruction::Claim(req) => claim(program_id, accounts, req),
        }
    } else if HookInstruction::try_from_slice(instruction_data).is_ok() {
        let instruction = HookInstruction::try_from_slice(instruction_data)?;

        match instruction {
            HookInstruction::PostDispatch(req) => post_dispatch(program_id, accounts, req),
            HookInstruction::QuoteDispatch(req) => quote_dispatch(program_id, accounts, req),
        }
    } else {
        let instruction = OwnershipInstruction::try_from_slice(instruction_data)?;

        match instruction {
            OwnershipInstruction::TransferOwnership(req) => transfer_ownership(program_id, accounts, req),
            OwnershipInstruction::RenounceOwnership(req) => renounce_ownership(program_id, accounts, req),
        }
    }
}
