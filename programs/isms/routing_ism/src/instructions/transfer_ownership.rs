use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    program::{next_account_info},
    pubkey::Pubkey,
};
use hyperlane_arch_utils::ownership::{AccessControl, ReqTransferOwnership};
use crate::state::routing_ism::{RoutingIsm, RoutingIsmAccount};

/// Sets the owner of the Routing ISM.
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The owner account.
pub fn transfer_ownership(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqTransferOwnership,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Routing ISM PDA account.
    let routing_ism_info = next_account_info(account_iter)?;
    let mut routing_ism = RoutingIsm::verify_account_and_fetch_inner(program_id, routing_ism_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;

    routing_ism.transfer_ownership(owner_info, Some(req.new_owner))?;
    RoutingIsmAccount::from(routing_ism).store(routing_ism_info, false)?;

    Ok(())
}