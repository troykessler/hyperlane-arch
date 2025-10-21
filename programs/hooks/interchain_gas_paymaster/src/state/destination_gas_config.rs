use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;
use crate::state::interchain_gas_paymaster::EXCHANGE_RATE_SCALE;

pub type DestinationGasConfigAccount = AccountData<DestinationGasConfig>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct GasOracle {
    pub token_exchange_rate: u128,
    pub gas_price: u128,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct DestinationGasConfig {
    /// The domain id of the destination gas config.
    pub domain_id: u32,
    /// The id of the igp hook.
    pub hook_id: Bytes32,

    pub gas_oracle: GasOracle,
    pub gas_overhead: u128,

    /// The bump seed of the destination gas config PDA.
    pub bump: u8,
}

impl SizedData for DestinationGasConfig {
    fn size(&self) -> usize {
        // 4 byte domain id
        // 32 byte igp id
        // 32 byte gas oracle
        // 16 byte gas overhead
        // 1 byte bump seed
        4 + 32 + 32 + 16 + 1
    }
}

pub trait IDestinationGasConfig {
    fn quote_gas_payment(&self, gas_limit: u128) -> Result<u64, ProgramError>;
    fn destination_gas_limit(&self, gas_limit: u128) -> Result<u128, ProgramError>;
}

impl IDestinationGasConfig for DestinationGasConfig {
    fn quote_gas_payment(&self, gas_limit: u128) -> Result<u64, ProgramError> {
        let destination_gas_cost = gas_limit * self.gas_oracle.gas_price;
        let quote_lamports = destination_gas_cost * self.gas_oracle.token_exchange_rate / EXCHANGE_RATE_SCALE as u128;

        if quote_lamports > u64::MAX as u128 {
            return Err(ProgramError::InvalidArgument);
        }

        Ok(quote_lamports as u64)
    }

    fn destination_gas_limit(&self, gas_limit: u128) -> Result<u128, ProgramError> {
        Ok(self.gas_overhead + gas_limit)
    }
}

/// PDA seeds for the Message account.
#[macro_export]
macro_rules! destination_gas_config_pda_seeds {
    ($hook_id:expr, $domain_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"destination",
            b"-",
            b"gas",
            b"-",
            b"config",
            b"-",
            $hook_id.as_ref(),
            b"-",
            $domain_id.as_ref(),
        ]
    }};

    ($hook_id:expr, $domain_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"destination",
            b"-",
            b"gas",
            b"-",
            b"config",
            b"-",
            $hook_id.as_ref(),
            b"-",
            $domain_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl DestinationGasConfig {
    /// Verifies that the given account is the canonical Processed Message PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        destination_gas_config_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let destination_gas_config = DestinationGasConfigAccount::fetch(&mut &destination_gas_config_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            destination_gas_config_pda_seeds!(&destination_gas_config.hook_id, &destination_gas_config.domain_id.to_le_bytes(), destination_gas_config.bump),
            program_id,
        )?;
        if destination_gas_config_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if destination_gas_config_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*destination_gas_config)
    }

    /// Verifies that the given account is still uninitialized.
    pub fn verify_account_uninitialized(
        destination_gas_config_account_info: &AccountInfo<'_>,
    ) -> Result<bool, ProgramError> {
        if destination_gas_config_account_info.data_is_empty() && destination_gas_config_account_info.owner == &Pubkey::system_program() {
            return Ok(true);
        }
        Ok(false)
    }
}