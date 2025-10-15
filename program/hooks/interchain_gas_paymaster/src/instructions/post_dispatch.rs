use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::interfaces::ReqPostDispatch;
use crate::instructions::pay_for_gas::{pay_for_gas, ReqPayForGas};
use crate::state::interchain_gas_paymaster::DEFAULT_GAS;

/// Post dispatch of the Interchain Gas Paymaster.
///
/// Accounts:
/// 0. The interchain gas paymaster account.
/// 1. The payer and owner account.
/// 2. The destination gas config account.
pub fn post_dispatch(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqPostDispatch,
) -> ProgramResult {
    let gas_limit = req.metadata.map(|x| x.gas_limit).unwrap_or_else(||DEFAULT_GAS);

    pay_for_gas(program_id, accounts, ReqPayForGas {
        message_id: req.message.id(),
        destination_domain_id: req.message.destination,
        gas_limit: gas_limit as u128,
    })
}