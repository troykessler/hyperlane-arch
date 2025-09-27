use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccessControl, AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;

pub type MailboxAccount = AccountData<Mailbox>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct Mailbox {
    /// The id of the mailbox.
    pub mailbox_id: Bytes32,
    /// The local domain.
    pub local_domain: u32,
    /// The nonce of the mailbox.
    pub nonce: u32,

    /// The default ISM.
    pub default_ism: Option<Bytes32>,
    /// The default Hook.
    pub default_hook: Option<Bytes32>,
    /// The required Hook.
    pub required_hook: Option<Bytes32>,

    /// Latest dispatched message, used for auth in hooks
    pub latest_dispatched_message: Bytes32,
    /// Sequence for process, used for better indexing
    pub process_sequence: u32,

    /// The owner of this program, which has privileged permissions.
    pub owner: Option<Pubkey>,
    /// The bump seed of the Mailbox PDA.
    pub bump: u8,
}

impl SizedData for Mailbox {
    fn size(&self) -> usize {
        // 32 byte mailbox_id
        // 4 byte local_domain
        // 4 byte nonce
        // 33 byte default_ism (1 byte enum variant, 32 byte pubkey)
        // 33 byte default_hook (1 byte enum variant, 32 byte pubkey)
        // 33 byte required_hook (1 byte enum variant, 32 byte pubkey)
        // 32 byte latest_dispatched_message
        // 4 byte process_sequence
        // 33 byte owner (1 byte enum variant, 32 byte pubkey)
        // 1 byte bump seed
        32 + 4 + 4 + 33 + 33 + 33 + 32 + 4 + 33 + 1
    }
}

/// PDA seeds for the Mailbox account.
#[macro_export]
macro_rules! mailbox_pda_seeds {
    ($mailbox_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"mailbox",
            b"-",
            $mailbox_id.as_ref(),
        ]
    }};

    ($mailbox_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"mailbox",
            b"-",
            $mailbox_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl Mailbox {
    /// Verifies that the given account is the canonical Mailbox PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        mailbox_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let mailbox = MailboxAccount::fetch(&mut &mailbox_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            mailbox_pda_seeds!(mailbox.mailbox_id, mailbox.bump),
            program_id,
        )?;
        if mailbox_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if mailbox_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*mailbox)
    }
}

impl AccessControl for Mailbox {
    fn owner(&self) -> Option<&Pubkey> {
        self.owner.as_ref()
    }

    fn set_owner(&mut self, owner: Option<Pubkey>) -> Result<(), ProgramError> {
        self.owner = owner;
        Ok(())
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct DispatchIdEvent {
    pub message_id: Bytes32,
    pub sequence: u32,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct DispatchEvent {
    pub destination: u32,
    pub recipient: Bytes32,
    pub message: Vec<u8>,
    pub sequence: u32,
}
