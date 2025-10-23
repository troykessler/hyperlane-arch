use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MerkleRootMultisigIsmError};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;
use crate::state::merkle_root_multisig_ism::{MerkleRootMultisigIsm, MerkleRootMultisigIsmAccount};

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the merkle root multisig ism
    pub ism_id: Bytes32,
    /// The validators of the multisig.
    pub validators: Vec<EthAddress>,
    /// The threshold of the multisig.
    pub threshold: usize,
}

/// Creates a Merkle Root Multisig Ism.
///
/// Accounts:
/// 0. The merkle root multisig ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let merkle_root_multisig_ism_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MerkleRootMultisigIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MerkleRootMultisigIsmError::UnauthorizedAccess.into());
    }

    let (merkle_root_multisig_ism_key, merkle_root_multisig_ism_bump) =
        Pubkey::find_program_address(ism_pda_seeds!(req.ism_id), program_id);

    assert!(merkle_root_multisig_ism_info.key.eq(&merkle_root_multisig_ism_key));

    if is_pda_account_initialized(merkle_root_multisig_ism_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    assert!(req.validators.len().ge(&req.threshold));

    let merkle_root_multisig_ism_account = MerkleRootMultisigIsmAccount::from(MerkleRootMultisigIsm {
        merkle_root_multisig_ism_id: req.ism_id,
        validators: req.validators,
        threshold: req.threshold,
        module_type: IsmTypes::MerkleRootMultisig,
        bump: merkle_root_multisig_ism_bump,
    });

    create_pda_account(
        payer_info,
        merkle_root_multisig_ism_account.size(),
        program_id,
        system_program_info,
        merkle_root_multisig_ism_info,
        ism_pda_seeds!(req.ism_id, merkle_root_multisig_ism_bump),
    )?;

    merkle_root_multisig_ism_account.store(merkle_root_multisig_ism_info, false)?;

    msg!("Merkle Root Multisig Ism {} initialized", merkle_root_multisig_ism_info.key.to_string());
    Ok(())
}