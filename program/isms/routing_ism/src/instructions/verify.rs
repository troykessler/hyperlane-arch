use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::account::AccountMeta;
use arch_program::instruction::Instruction;
use arch_program::program::invoke;
use crate::error::{RoutingIsmError};
use hyperlane_arch_utils::interfaces::{IsmInstruction, ReqIsmVerify};
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::HyperlaneMessage;
use crate::state::route::Route;
use crate::state::routing_ism::{RoutingIsm};

/// Verifies the hyperlane message against the ISM
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The payer and owner account.
/// 2. The route account
/// 3. The sub ism account.
/// 4. The sub ism program account.
pub fn verify(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqIsmVerify,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let routing_ism_info = next_account_info(account_iter)?;
    let routing_ism = RoutingIsm::verify_account_and_fetch_inner(program_id, routing_ism_info)?;

    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(RoutingIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(RoutingIsmError::UnauthorizedAccess.into());
    }

    let message: HyperlaneMessage = req.message.clone().into();

    let route_info = next_account_info(account_iter)?;
    let route = Route::verify_account_and_fetch_inner(program_id, route_info, routing_ism.ism_id, message.destination)?;

    let (sub_ism_key, _) =
        Pubkey::find_program_address(ism_pda_seeds!(route.ism_id), program_id);

    let sub_ism_info = next_account_info(account_iter)?;
    let sub_ism_program_info = next_account_info(account_iter)?;

    assert!(sub_ism_info.key.eq(&sub_ism_key));
    assert!(sub_ism_info.owner.eq(sub_ism_program_info.key));

    let result = invoke(
        &Instruction {
            program_id: sub_ism_program_info.key.clone(),
            data: borsh::to_vec(&IsmInstruction::Verify(req))?,
            accounts: vec![
                AccountMeta::new(sub_ism_info.key.clone(), false),
                AccountMeta::new(payer_info.key.clone(), true),
            ]
        },
        &[sub_ism_info.clone(), payer_info.clone()],
    );
    msg!("invoke result: {:?}", result);

    msg!("Verified message {:x?}", message.id());
    Ok(())
}