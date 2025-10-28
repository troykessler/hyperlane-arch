use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use spl_math::uint::U256;
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::ownership::{AccessControl};
use hyperlane_arch_utils::hook_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use bytemuck::{Pod, Zeroable};

pub const EXCHANGE_RATE_SCALE: u64 = 10_000_000_000u64; // 1e10
pub const DEFAULT_GAS: u128 = 50_000u128;
pub const MAX_DESTINATION_GAS_CONFIG_ENTRIES: usize = 1_000;

pub type InterchainGasPaymasterAccount = AccountData<InterchainGasPaymaster>;

#[repr(C, align(16))]
#[derive(Debug, Clone, PartialEq, Copy, Zeroable, Pod)]
pub struct DestinationGasConfig {
    pub domain_id: u32,
    pub _p0: [u8; 12],
    pub token_exchange_rate: u128,
    pub gas_price: u128,
    pub gas_overhead: u128,
}

#[repr(C, align(16))]
#[derive(Debug, Clone, PartialEq, Copy, Zeroable, Pod)]
pub struct DestinationGasConfigMap {
    pub length: u64,
    pub _p0: [u8; 8],
    pub entries: [DestinationGasConfig; MAX_DESTINATION_GAS_CONFIG_ENTRIES],
}

impl DestinationGasConfigMap {
    pub fn new() -> Self {
        Self {
            length: 0,
            _p0: [0; 8],
            entries: [DestinationGasConfig {
                domain_id: 0,
                _p0: [0; 12],
                token_exchange_rate: 0,
                gas_price: 0,
                gas_overhead: 0,
            }; MAX_DESTINATION_GAS_CONFIG_ENTRIES],
        }
    }

    pub fn len(&self) -> usize {
        self.length as usize
    }

    pub fn max_space() -> usize {
        size_of::<Self>()
    }

    pub fn add_entry(&mut self, config: DestinationGasConfig) -> Result<(), ProgramError> {
        let len = self.len();
        if len >= MAX_DESTINATION_GAS_CONFIG_ENTRIES {
            return Err(ProgramError::AccountDataTooSmall);
        }
        // Prevent duplicate ids
        if self.entries[..len].iter().any(|e| e.domain_id == config.domain_id) {
            return Err(ProgramError::InvalidArgument);
        }
        self.entries[len] = config;
        self.length += 1;
        Ok(())
    }

    pub fn remove_entry(&mut self, domain_id: u32) -> Result<(), ProgramError> {
        let len = self.len();
        for i in 0..len {
            if self.entries[i].domain_id == domain_id {
                // Move last element to fill gap
                self.entries[i] = self.entries[len - 1];
                self.entries[len - 1] = DestinationGasConfig {
                    domain_id: 0,
                    _p0: [0; 12],
                    token_exchange_rate: 0,
                    gas_price: 0,
                    gas_overhead: 0,
                };
                self.length -= 1;
                return Ok(());
            }
        }
        Err(ProgramError::InvalidArgument)
    }
}

pub trait IDestinationGasConfig {
    fn quote_gas_payment(&self, gas_limit: u128) -> Result<u64, ProgramError>;
    fn destination_gas_limit(&self, gas_limit: u128) -> Result<u128, ProgramError>;
}

impl IDestinationGasConfig for DestinationGasConfig {
    fn quote_gas_payment(&self, gas_limit: u128) -> Result<u64, ProgramError> {
        let destination_gas_cost = U256::from(gas_limit) * U256::from(self.gas_price);
        let quote_lamports = destination_gas_cost * U256::from(self.token_exchange_rate) / U256::from(EXCHANGE_RATE_SCALE);

        if quote_lamports > U256::from(u64::MAX) {
            return Err(ProgramError::InvalidArgument);
        }

        Ok(quote_lamports.as_u64())
    }

    fn destination_gas_limit(&self, gas_limit: u128) -> Result<u128, ProgramError> {
        Ok(self.gas_overhead + gas_limit)
    }
}

#[repr(C, align(32))]
#[derive(Debug, Clone, PartialEq, Copy, Zeroable, Pod)]
pub struct InterchainGasPaymaster {
    /// The id of the igp hook.
    pub hook_id: Bytes32,
    /// The beneficiary that can receive native tokens paid into this program.
    pub beneficiary: Pubkey,

    /// The type of hook.
    pub hook_type: u8,
    pub _p0: [u8; 31],

    /// The balance of the igp account in lamports.
    pub balance: u64,
    pub _p1: [u8; 24],

    /// The destination gas configs.
    pub destination_gas_configs: DestinationGasConfigMap,
    pub _p2: [u8; 16],

    /// The owner of this program, which has privileged permissions.
    pub owner: Pubkey,

    /// The bump seed of the igp hook PDA.
    pub bump: u8,
    pub _p3: [u8; 31],
}

impl SizedData for InterchainGasPaymaster {
    fn size(&self) -> usize {
        // 32 byte hook_id
        // 32 byte beneficiary
        // 8 byte hook type
        // 8 byte balance

        // 32 byte owner
        // 1 byte bump seed

        // 4 + (N * (4 + 16 + 16 + 16)) 4 + (N * (domain_id + destination_gas_config)
        32 + 32 + 8 + 8 + 32 + 1 + 4 + (self.destination_gas_configs.len() * (4 + 16 + 16 + 16))
    }
}

impl InterchainGasPaymaster {
    /// Verifies that the given account is the canonical InterchainGasPaymaster PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner<'a>(
        program_id: &Pubkey,
        interchain_gas_paymaster_account_info: &'a AccountInfo<'a>,
    ) -> Result<&'a mut Self, ProgramError> {
        let mut data = interchain_gas_paymaster_account_info.try_borrow_mut_data()?;
        let interchain_gas_paymaster = unsafe { &mut *(data.as_mut_ptr() as *mut InterchainGasPaymaster) };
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

        Ok(interchain_gas_paymaster)
    }
}

impl AccessControl for InterchainGasPaymaster {
    fn owner(&self) -> Option<&Pubkey> {
        Some(&self.owner)
    }

    fn set_owner(&mut self, owner: Option<Pubkey>) -> Result<(), ProgramError> {
        if let Some(owner) = owner {
            self.owner = owner;
        } else {
            self.owner = Pubkey::zeroed();
        }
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
