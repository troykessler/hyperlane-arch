use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MerkleRootMultisigIsmError};
use hyperlane_arch_utils::eth::verify_multisig;
use hyperlane_arch_utils::merkle::merkle_root_from_branch;
use hyperlane_arch_utils::message::HyperlaneMessage;
use hyperlane_arch_utils::metadata::MultisigIsmMerkleRootMetadata;
use crate::state::merkle_root_multisig_ism::{MerkleRootMultisigIsm};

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
/// 0. The merkle root multisig ism account.
/// 1. The payer and owner account.
pub fn verify(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqVerify,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let merkle_root_multisig_ism_info = next_account_info(account_iter)?;
    let merkle_root_multisig_ism = MerkleRootMultisigIsm::verify_account_and_fetch_inner(program_id, merkle_root_multisig_ism_info)?;

    let payer_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MerkleRootMultisigIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MerkleRootMultisigIsmError::UnauthorizedAccess.into());
    }

    let metadata: MultisigIsmMerkleRootMetadata = req.metadata.into();

    let message: HyperlaneMessage = req.message.into();
    let signed_root = merkle_root_from_branch(
        message.id(),
        &metadata.merkle_proof,
        metadata.message_index,
    );

    let digest = message.digest(
        metadata.origin_merkle_tree_hook,
        signed_root.into(),
        metadata.signed_checkpoint_index,
    );

    let result = verify_multisig(
        digest,
        &metadata.validator_signatures,
        &merkle_root_multisig_ism.validators,
        merkle_root_multisig_ism.threshold,
    );

    if !result {
        return Err(MerkleRootMultisigIsmError::VerifyNotAccepted.into());
    }

    msg!("Verified message {:x?}", message.id());
    Ok(())
}