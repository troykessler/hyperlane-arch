use arch_program::{account::AccountInfo, entrypoint::{ProgramResult}, msg, program::{next_account_info}, pubkey::Pubkey};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{close_pda_account};
use hyperlane_arch_utils::ownership::AccessControl;
use crate::route_pda_seeds;
use crate::state::route::{Route};
use crate::state::routing_ism::{RoutingIsm};

/// Instruction data for the remove route instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqRemoveRoute {
    pub domain_id: u32,
}

/// Removes a route in the routing ism.
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
/// 3. The route account.
pub fn remove_route(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqRemoveRoute,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    // Account 0: Routing ism PDA account.
    let routing_ism_info = next_account_info(account_iter)?;
    let routing_ism = RoutingIsm::verify_account_and_fetch_inner(program_id, routing_ism_info)?;

    // Account 1: The owner account.
    let owner_info = next_account_info(account_iter)?;
    // Errors if the owner account isn't correct or isn't a signer.
    routing_ism.ensure_owner_signer(owner_info)?;

    // Account 2: The system program account.
    let system_program_info = next_account_info(account_iter)?;

    // Account 3: The route account.
    let route_info = next_account_info(account_iter)?;
    let route = Route::verify_account_and_fetch_inner(program_id, route_info, routing_ism.ism_id, req.domain_id)?;

    close_pda_account(
        owner_info,
        system_program_info,
        route_info,
        route_pda_seeds!(routing_ism.ism_id, req.domain_id.to_le_bytes(), route.bump),
    )?;

    msg!("Removed route in routing ism");
    Ok(())
}