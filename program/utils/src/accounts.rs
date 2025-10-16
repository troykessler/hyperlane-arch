use arch_program::account::AccountInfo;
use arch_program::program::{invoke_signed};
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use arch_program::rent::minimum_rent;
use arch_program::{msg, system_instruction};
use borsh::{BorshDeserialize, BorshSerialize};

// Translated to ArchVM from original SVM implementation:
// https://github.com/hyperlane-xyz/hyperlane-monorepo/blob/main/rust/sealevel/libraries/account-utils/src/lib.rs
// https://github.com/hyperlane-xyz/hyperlane-monorepo/blob/main/rust/sealevel/libraries/access-control/src/lib.rs

/// Data that has a predictable size when serialized.
pub trait SizedData {
    /// Returns the size of the data when serialized.
    fn size(&self) -> usize;
}

/// Serializable data intended to be used by `AccountData`.
/// Consider removing the `Default` binding in the future.
pub trait Data: BorshDeserialize + BorshSerialize + Default {}

impl<T> Data for T where T: BorshDeserialize + BorshSerialize + Default {}

/// Account data structure wrapper type that handles initialization and (de)serialization.
///
/// (De)serialization is done with borsh and the "on-disk" format is as follows:
/// {
///     initialized: bool,
///     data: T,
/// }
#[derive(Debug, Default)]
pub struct AccountData<T> {
    data: Box<T>,
}

impl<T> AccountData<T> {
    pub fn new(data: T) -> Self {
        Self {
            data: Box::new(data),
        }
    }
}

impl<T> From<T> for AccountData<T> {
    fn from(data: T) -> Self {
        Self::new(data)
    }
}

impl<T> From<Box<T>> for AccountData<T> {
    fn from(data: Box<T>) -> Self {
        Self { data }
    }
}

impl<T> SizedData for AccountData<T>
where
    T: SizedData,
{
    fn size(&self) -> usize {
        // Add an extra byte for the initialized flag.
        1 + self.data.size()
    }
}

impl<T> AccountData<T>
where
    T: Data,
{
    pub fn into_inner(self) -> Box<T> {
        self.data
    }

    /// Deserializes the account data from the given slice.
    pub fn fetch_data(buf: &mut &[u8]) -> Result<Option<Box<T>>, ProgramError> {
        if buf.is_empty() {
            return Ok(None);
        }
        // Account data is zero initialized.
        let initialized = bool::deserialize(buf)?;
        let data = if initialized {
            Some(T::deserialize(buf).map(Box::new)?)
        } else {
            None
        };
        Ok(data)
    }

    /// Deserializes the account data from the given slice and wraps it in an `AccountData`.
    pub fn fetch(buf: &mut &[u8]) -> Result<Self, ProgramError> {
        Ok(Self::from(Self::fetch_data(buf)?.unwrap_or_default()))
    }

    // Optimistically write then realloc on failure.
    // If we serialize and calculate len before realloc we will waste heap space as there is no
    // free(). Tradeoff between heap usage and compute budget.
    pub fn store(
        &self,
        account: &AccountInfo<'_>,
        allow_realloc: bool,
    ) -> Result<(), ProgramError> {
        if !account.is_writable || account.is_executable {
            return Err(ProgramError::InvalidAccountData);
        }
        let realloc_increment = 1024;
        loop {
            // Create new scope to ensure `guard` is dropped before
            // potential reallocation.
            let data_len = {
                let mut guard = account.try_borrow_mut_data()?;
                let data = &mut *guard;
                let data_len = data.len();

                match self.store_in_slice(data) {
                    Ok(_) => break,
                    Err(err) => match err.kind() {
                        std::io::ErrorKind::WriteZero => {
                            if !allow_realloc {
                                return Err(ProgramError::BorshIoError(err.to_string()));
                            }
                        }
                        _ => return Err(ProgramError::BorshIoError(err.to_string())),
                    },
                };

                data_len
            };

            account.realloc(data_len + realloc_increment, false)?;
        }
        Ok(())
    }

    pub fn store_in_slice(&self, target: &mut [u8]) -> Result<(), Box<std::io::Error>> {
        // Create a new slice so that this new slice
        // is updated to point to the unwritten data during serialization, and not `target` itself.

        let mut writable_target: &mut [u8] = &mut *target;
        true.serialize(&mut writable_target)
            .and_then(|_| self.data.serialize(&mut writable_target))?;
        Ok(())
    }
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
}

pub fn create_pda_account<'a>(
    payer: &AccountInfo<'a>,
    space: usize,
    owner: &Pubkey,
    system_program: &AccountInfo<'a>,
    new_pda_account: &AccountInfo<'a>,
    new_pda_signer_seeds: &[&[u8]],
) -> Result<(), ProgramError> {
    invoke_signed(
        &system_instruction::create_account(
            payer.key,
            new_pda_account.key,
            minimum_rent(space),
            space as u64,
            owner,
        ),
        &[
            payer.clone(),
            new_pda_account.clone(),
            system_program.clone(),
        ],
        &[new_pda_signer_seeds],
    )
}

pub fn close_pda_account<'a>(
    payer: &AccountInfo<'a>,
    system_program: &AccountInfo<'a>,
    pda_account: &AccountInfo<'a>,
    pda_signer_seeds: &[&[u8]],
) -> Result<(), ProgramError> {
    invoke_signed(
        &system_instruction::transfer(pda_account.key, payer.key, pda_account.lamports()),
        &[pda_account.clone(), payer.clone(), system_program.clone()],
        &[pda_signer_seeds],
    )?;

    **pda_account.try_borrow_mut_lamports()? = 0;
    Ok(())
}