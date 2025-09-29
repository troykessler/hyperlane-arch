use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::eth::EthAddress;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::IsmTypes;

pub type MessageIdMultisigIsmAccount = AccountData<MessageIdMultisigIsm>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct MessageIdMultisigIsm {
    /// The id of the message id multisig ism.
    pub message_id_multisig_ism_id: Bytes32,
    /// The validators of the multisig.
    pub validators: Vec<EthAddress>,
    /// The threshold of the multisig.
    pub threshold: usize,
    /// The type of ISM.
    pub module_type: IsmTypes,
    /// The bump seed of the message id multisig ism PDA.
    pub bump: u8,
}

impl SizedData for MessageIdMultisigIsm {
    fn size(&self) -> usize {
        // 32 byte message_id_multisig_ism_id
        // 4 + (space(T) * amount) validators
        // 8 byte threshold
        // 8 byte module_type
        // 1 byte bump seed
        32 + 4 + (20 * self.validators.len()) + 8 + 8 + 1
    }
}

/// PDA seeds for the Message Id Multisig ISM account.
#[macro_export]
macro_rules! message_id_multisig_ism_pda_seeds {
    ($message_id_multisig_ism_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"message",
            b"-",
            b"id",
            b"-",
            b"multisig",
            b"-",
            b"ism",
            b"-",
            $message_id_multisig_ism_id.as_ref(),
        ]
    }};

    ($message_id_multisig_ism_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"message",
            b"-",
            b"id",
            b"-",
            b"multisig",
            b"-",
            b"ism",
            b"-",
            $message_id_multisig_ism_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl MessageIdMultisigIsm {
    /// Verifies that the given account is the canonical MessageIdMultisigIsm PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        message_id_multisig_ism_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let message_id_multisig_ism = MessageIdMultisigIsmAccount::fetch(&mut &message_id_multisig_ism_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            message_id_multisig_ism_pda_seeds!(message_id_multisig_ism.message_id_multisig_ism_id, message_id_multisig_ism.bump),
            program_id,
        )?;
        if message_id_multisig_ism_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if message_id_multisig_ism_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*message_id_multisig_ism)
    }
}
