use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;

pub type ProcessedMessageAccount = AccountData<ProcessedMessage>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct ProcessedMessage {
    /// The id of the processed message.
    pub message_id: Bytes32,
    /// The bump seed of the Processed Message PDA.
    pub bump: u8,
}

impl SizedData for ProcessedMessage {
    fn size(&self) -> usize {
        // 32 byte message_id
        // 1 byte bump seed
        32 + 1
    }
}

/// PDA seeds for the Message account.
#[macro_export]
macro_rules! processed_message_pda_seeds {
    ($message_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"processed",
            b"-",
            b"message",
            b"-",
            $message_id.as_ref(),
        ]
    }};

    ($message_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"processed",
            b"-",
            b"message",
            b"-",
            $message_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl ProcessedMessage {
    /// Verifies that the given account is the canonical Processed Message PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        processed_message_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let processed_message = ProcessedMessageAccount::fetch(&mut &processed_message_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            processed_message_pda_seeds!(processed_message.message_id, processed_message.bump),
            program_id,
        )?;
        if processed_message_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if processed_message_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*processed_message)
    }

    /// Verifies that the given account is still uninitialized.
    pub fn verify_account_uninitialized(
        processed_message_account_info: &AccountInfo<'_>,
    ) -> Result<bool, ProgramError> {
        if processed_message_account_info.data_is_empty() && processed_message_account_info.owner == &Pubkey::system_program() {
            return Ok(true);
        }
        Ok(false)
    }
}