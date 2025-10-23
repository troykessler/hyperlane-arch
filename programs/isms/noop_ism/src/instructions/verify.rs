use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program::set_return_data;
use hyperlane_arch_utils::interfaces::ReqIsmVerify;
use crate::error::{NoopIsmError};
use hyperlane_arch_utils::message::HyperlaneMessage;
use crate::state::noop_ism::{NoopIsm};

/// Verifies the hyperlane message against the ISM
///
/// Accounts:
/// 0. The message id multisig ism account.
/// 1. The payer and owner account.
pub fn verify(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqIsmVerify,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let noop_ism_info = next_account_info(account_iter)?;
    let _ = NoopIsm::verify_account_and_fetch_inner(program_id, noop_ism_info)?;

    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(NoopIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(NoopIsmError::UnauthorizedAccess.into());
    }

    // TODO: can we return a custom error here? currently panicking if message is invalid
    let message: HyperlaneMessage = req.message.into();

    set_return_data(borsh::to_vec(&true)?.as_slice());

    msg!("Verified message {:x?}", message.id());
    Ok(())
}