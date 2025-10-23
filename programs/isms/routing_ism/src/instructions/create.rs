use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{RoutingIsmError};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::{ism_pda_seeds};
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;
use crate::state::routing_ism::{RoutingIsm, RoutingIsmAccount};

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the routing ism
    pub ism_id: Bytes32,
}

/// Creates a Routing Ism.
///
/// Accounts:
/// 0. The routing ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let routing_ism_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(RoutingIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(RoutingIsmError::UnauthorizedAccess.into());
    }

    let (routing_ism_key, routing_ism_bump) =
        Pubkey::find_program_address(ism_pda_seeds!(req.ism_id), program_id);

    assert!(routing_ism_info.key.eq(&routing_ism_key));

    if is_pda_account_initialized(routing_ism_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    let routing_ism_account = RoutingIsmAccount::from(RoutingIsm {
        ism_id: req.ism_id,
        module_type: IsmTypes::Routing,

        owner: Some(payer_info.key.clone()),
        bump: routing_ism_bump,
    });

    create_pda_account(
        payer_info,
        routing_ism_account.size(),
        program_id,
        system_program_info,
        routing_ism_info,
        ism_pda_seeds!(req.ism_id, routing_ism_bump),
    )?;

    routing_ism_account.store(routing_ism_info, false)?;

    msg!("Message Id Multisig Ism {} initialized", routing_ism_info.key.to_string());
    Ok(())
}