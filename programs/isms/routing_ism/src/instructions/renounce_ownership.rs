use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program::{next_account_info},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::ownership::{AccessControl, ReqRenounceOwnership};
use crate::state::routing_ism::{RoutingIsm, RoutingIsmAccount};

/// Renounces the owner of the Routing ISM.
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The owner account.
pub fn renounce_ownership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    _req: ReqRenounceOwnership,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Routing ISM PDA account.
    let routing_ism_info = next_account_info(account_iter)?;
    let mut routing_ism = RoutingIsm::verify_account_and_fetch_inner(program_id, routing_ism_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;

    routing_ism.renounce_ownership(owner_info)?;
    RoutingIsmAccount::from(routing_ism).store(routing_ism_info, false)?;

    Ok(())
}