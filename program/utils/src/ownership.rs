use arch_program::account::AccountInfo;
use arch_program::msg;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};

/// Instruction data for the transfer ownership instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqTransferOwnership {
    /// The new owner.
    pub new_owner: Pubkey,
}

/// Instruction data for the renounce ownership instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqRenounceOwnership {}

/// Instructions that can be performed on all programs which use AccessControl.
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum OwnershipInstruction {
    TransferOwnership(ReqTransferOwnership),
    RenounceOwnership(ReqRenounceOwnership),
}

pub trait AccessControl {
    fn owner(&self) -> Option<&Pubkey>;

    /// Returns Ok(()) if `maybe_owner` is the owner and is a signer.
    fn ensure_owner_signer(&self, maybe_owner: &AccountInfo) -> Result<(), ProgramError> {
        // Owner cannot be None.
        let owner = self.owner().ok_or(ProgramError::InvalidArgument)?;

        if !maybe_owner.is_signer {
            return Err(ProgramError::MissingRequiredSignature);
        }
        if owner != maybe_owner.key {
            return Err(ProgramError::InvalidArgument);
        }
        Ok(())
    }

    /// Note this does not check that the existing owner is a signer,
    /// nor does it serialize the change to the account.
    fn set_owner(&mut self, new_owner: Option<Pubkey>) -> Result<(), ProgramError>;

    /// Sets ownership if the `existing_owner` is the current owner and is a signer.
    /// Errors if `existing_owner` is not a signer or is not the current owner.
    /// Note this does not serialize the change to the account.
    fn transfer_ownership(
        &mut self,
        maybe_existing_owner: &AccountInfo,
        new_owner: Option<Pubkey>,
    ) -> Result<(), ProgramError> {
        self.ensure_owner_signer(maybe_existing_owner)?;
        self.set_owner(new_owner)?;
        msg!("Ownership transferred to {:?}", new_owner);
        Ok(())
    }

    /// Renounces the ownership of the `existing_owner`. If the ownership is renounced
    /// functions that use `ensure_owner_signer` will fail can not be called again.
    /// Errors if `existing_owner` is not a signer or is not the current owner.
    /// Note this does not serialize the change to the account.
    fn renounce_ownership(
        &mut self,
        maybe_existing_owner: &AccountInfo,
    ) -> Result<(), ProgramError> {
        self.ensure_owner_signer(maybe_existing_owner)?;
        self.set_owner(None)?;
        msg!("Renounced ownership");
        Ok(())
    }
}