use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{create_pda_account, SizedData};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::ownership::AccessControl;
use crate::route_pda_seeds;
use crate::state::route::{Route, RouteAccount};
use crate::state::routing_ism::{RoutingIsm};

/// Instruction data for the set route instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqSetRoute {
    pub domain_id: u32,
    pub ism_id: Bytes32,
}

/// Sets a route in the routing ism.
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
/// 3. The route account.
pub fn set_route(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqSetRoute,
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

    let (route_key, route_bump) =
        Pubkey::find_program_address(route_pda_seeds!(routing_ism.ism_id, req.domain_id.to_le_bytes()), program_id);

    assert!(route_info.key.eq(&route_key));

    let route_account = RouteAccount::from(Route {
        ism_id: req.ism_id,
        bump: route_bump,
    });

    create_pda_account(
        owner_info,
        route_account.size(),
        program_id,
        system_program_info,
        route_info,
        route_pda_seeds!(routing_ism.ism_id, req.domain_id.to_le_bytes(), route_bump),
    )?;

    route_account.store(route_info, false)?;

    msg!("Set route in routing ism");
    Ok(())
}