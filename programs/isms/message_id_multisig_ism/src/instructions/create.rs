use arch_program::{
    account::AccountInfo,
    entrypoint::{ProgramResult},
    msg,
    program::{next_account_info},
    pubkey::Pubkey,
};
use arch_program::program_error::ProgramError;
use borsh::{BorshDeserialize, BorshSerialize};
use crate::error::{MessageIdMultisigIsmError};
use hyperlane_arch_utils::accounts::{create_pda_account, is_pda_account_initialized, SizedData};
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;
use crate::state::message_id_multisig_ism::{MessageIdMultisigIsm, MessageIdMultisigIsmAccount};

/// Instruction data for the Initialize instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqCreate {
    /// The id of the message id multisig ism
    pub ism_id: Bytes32,
    /// The validators of the multisig.
    pub validators: Vec<EthAddress>,
    /// The threshold of the multisig.
    pub threshold: usize,
}

/// Creates a Message Id Multisig Ism.
///
/// Accounts:
/// 0. The message id multisig ism account.
/// 1. The payer and owner account.
/// 2. The system program account.
pub fn create(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    req: ReqCreate,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let message_id_multisig_ism_info = next_account_info(account_iter)?;
    let payer_info = next_account_info(account_iter)?;
    let system_program_info = next_account_info(account_iter)?;

    // Verify account permissions
    if !payer_info.is_writable {
        return Err(MessageIdMultisigIsmError::InvalidAccount.into());
    }

    if !payer_info.is_signer {
        return Err(MessageIdMultisigIsmError::UnauthorizedAccess.into());
    }

    let (message_id_multisig_ism_key, message_id_multisig_ism_bump) =
        Pubkey::find_program_address(ism_pda_seeds!(req.ism_id), program_id);

    assert!(message_id_multisig_ism_info.key.eq(&message_id_multisig_ism_key));

    if is_pda_account_initialized(message_id_multisig_ism_info)? {
        return Err(ProgramError::AccountAlreadyInitialized)
    }

    assert!(req.validators.len().ge(&req.threshold));

    let message_id_multisig_ism_account = MessageIdMultisigIsmAccount::from(MessageIdMultisigIsm {
        message_id_multisig_ism_id: req.ism_id,
        validators: req.validators,
        threshold: req.threshold,
        module_type: IsmTypes::MessageIdMultisig,
        bump: message_id_multisig_ism_bump,
    });

    create_pda_account(
        payer_info,
        message_id_multisig_ism_account.size(),
        program_id,
        system_program_info,
        message_id_multisig_ism_info,
        ism_pda_seeds!(req.ism_id, message_id_multisig_ism_bump),
    )?;

    message_id_multisig_ism_account.store(message_id_multisig_ism_info, false)?;

    msg!("Message Id Multisig Ism {} initialized", message_id_multisig_ism_info.key.to_string());
    Ok(())
}