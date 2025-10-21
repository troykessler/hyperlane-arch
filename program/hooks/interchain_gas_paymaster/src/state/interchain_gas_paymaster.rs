use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::ownership::{AccessControl};
use hyperlane_arch_utils::hook_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::types::HookTypes;

pub const EXCHANGE_RATE_SCALE: u64 = 10_000_000_000u64; // 1e10
pub const DEFAULT_GAS: u128 = 50_000u128;

pub type InterchainGasPaymasterAccount = AccountData<InterchainGasPaymaster>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct InterchainGasPaymaster {
    /// The id of the igp hook.
    pub hook_id: Bytes32,
    /// The beneficiary that can receive native tokens paid into this program.
    pub beneficiary: Pubkey,
    /// The type of hook.
    pub hook_type: HookTypes,
    /// The balance of the igp account in lamports.
    pub balance: u64,

    /// The owner of this program, which has privileged permissions.
    pub owner: Option<Pubkey>,
    /// The bump seed of the igp hook PDA.
    pub bump: u8,
}

impl SizedData for InterchainGasPaymaster {
    fn size(&self) -> usize {
        // 32 byte hook_id
        // 32 byte beneficiary
        // 8 byte hook type
        // 8 byte balance

        // 32 byte owner
        // 1 byte bump seed
        32 + 32 + 8 + 8 + 32 + 1
    }
}

impl InterchainGasPaymaster {
    /// Verifies that the given account is the canonical InterchainGasPaymaster PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        interchain_gas_paymaster_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let interchain_gas_paymaster = InterchainGasPaymasterAccount::fetch(&mut &interchain_gas_paymaster_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            hook_pda_seeds!(interchain_gas_paymaster.hook_id, interchain_gas_paymaster.bump),
            program_id,
        )?;
        if interchain_gas_paymaster_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if interchain_gas_paymaster_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*interchain_gas_paymaster)
    }
}

impl AccessControl for InterchainGasPaymaster {
    fn owner(&self) -> Option<&Pubkey> {
        self.owner.as_ref()
    }

    fn set_owner(&mut self, owner: Option<Pubkey>) -> Result<(), ProgramError> {
        self.owner = owner;
        Ok(())
    }
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct GasPaymentEvent {
    pub message_id: Bytes32,
    pub destination_domain_id: u32,
    pub gas_limit: u128,
    pub required_payment: u64
}
