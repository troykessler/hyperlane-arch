use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MessageIdMultisigIsmError};
use hyperlane_arch_utils::eth::verify_multisig;
use hyperlane_arch_utils::message::HyperlaneMessage;
use hyperlane_arch_utils::metadata::MultisigIsmMessageIdMetadata;
use crate::state::message_id_multisig_ism::{MessageIdMultisigIsm};

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqVerify {
    /// The metadata.
    pub metadata: Vec<u8>,
    /// The raw message.
    pub message: Vec<u8>,
}

/// Verifies the hyperlane message against the ISM
///
/// Accounts:
/// 0. The message id multisig ism account.
/// 1. The payer and owner account.
pub fn verify(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqVerify,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let message_id_multisig_ism_info = next_account_info(account_iter)?;
    let message_id_multisig_ism = MessageIdMultisigIsm::verify_account_and_fetch_inner(program_id, message_id_multisig_ism_info)?;

    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MessageIdMultisigIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MessageIdMultisigIsmError::UnauthorizedAccess.into());
    }

    let metadata: MultisigIsmMessageIdMetadata = req.metadata.into();

    let message: HyperlaneMessage = req.message.into();
    let digest = message.digest(
        metadata.origin_merkle_tree_hook,
        metadata.merkle_root,
        metadata.merkle_index,
    );

    let result = verify_multisig(
        digest,
        &metadata.validator_signatures,
        &message_id_multisig_ism.validators,
        message_id_multisig_ism.threshold,
    );

    if !result {
        return Err(MessageIdMultisigIsmError::VerifyNotAccepted.into());
    }

    msg!("Verified message {:x?}", message.id());
    Ok(())
}