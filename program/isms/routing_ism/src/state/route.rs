use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::message::Bytes32;

pub type RouteAccount = AccountData<Route>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct Route {
    /// The id of the ism.
    pub ism_id: Bytes32,
    /// The bump seed of the route PDA.
    pub bump: u8,
}

impl SizedData for Route {
    fn size(&self) -> usize {
        // 32 byte ism_id
        // 1 byte bump seed
        32 + 1
    }
}

/// PDA seeds for the Message account.
#[macro_export]
macro_rules! route_pda_seeds {
    ($routing_ism_id:expr, $domain_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"route",
            b"-",
            $routing_ism_id.as_ref(),
            b"-",
            $domain_id.as_ref(),
        ]
    }};

    ($routing_ism_id:expr, $domain_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"route",
            b"-",
            $routing_ism_id.as_ref(),
            b"-",
            $domain_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

impl Route {
    /// Verifies that the given account is the canonical Processed Message PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        route_account_info: &AccountInfo<'_>,
        routing_ism_id: Bytes32,
        domain_id: u32,
    ) -> Result<Self, ProgramError> {
        let route = RouteAccount::fetch(&mut &route_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            route_pda_seeds!(routing_ism_id, domain_id.to_le_bytes(), route.bump),
            program_id,
        )?;
        if route_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if route_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*route)
    }

    /// Verifies that the given account is still uninitialized.
    pub fn verify_account_uninitialized(
        route_account_info: &AccountInfo<'_>,
    ) -> Result<bool, ProgramError> {
        if route_account_info.data_is_empty() && route_account_info.owner == &Pubkey::system_program() {
            return Ok(true);
        }
        Ok(false)
    }
}