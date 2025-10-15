use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    pubkey::Pubkey,
};
use arch_program::program::set_return_data;
use hyperlane_arch_utils::interfaces::{ReqQuoteDispatch};

/// Quote Post Dispatch.
pub fn quote_dispatch(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    _req: ReqQuoteDispatch,
) -> ProgramResult {
    set_return_data(0u128.to_le_bytes().as_slice());

    msg!("Merkle Tree Hook quote dispatch called");
    Ok(())
}