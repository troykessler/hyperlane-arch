use arch_program::account::AccountInfo;
use arch_program::program_error::ProgramError;
use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};
use hyperlane_arch_utils::ism_pda_seeds;
use hyperlane_arch_utils::message::Bytes32;
use hyperlane_arch_utils::ownership::AccessControl;
use hyperlane_arch_utils::types::IsmTypes;

pub type RoutingIsmAccount = AccountData<RoutingIsm>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct RoutingIsm {
    /// The id of the routing ism.
    pub ism_id: Bytes32,
    /// The type of ISM.
    pub module_type: IsmTypes,

    /// The owner of this program, which has privileged permissions.
    pub owner: Option<Pubkey>,
    /// The bump seed of the ism PDA.
    pub bump: u8,
}

impl SizedData for RoutingIsm {
    fn size(&self) -> usize {
        // 32 byte ism_id
        // 8 byte module_type
        // 33 byte owner (1 byte enum variant, 32 byte pubkey)
        // 1 byte bump seed
        32 + 8 + 33 + 1
    }
}

impl RoutingIsm {
    /// Verifies that the given account is the canonical RoutingIsm PDA and returns the deserialized inner data.
    pub fn verify_account_and_fetch_inner(
        program_id: &Pubkey,
        routing_ism_account_info: &AccountInfo<'_>,
    ) -> Result<Self, ProgramError> {
        let routing_ism = RoutingIsmAccount::fetch(&mut &routing_ism_account_info.data.borrow()[..])?.into_inner();
        let expected_inbox_key = Pubkey::create_program_address(
            ism_pda_seeds!(routing_ism.ism_id, routing_ism.bump),
            program_id,
        )?;
        if routing_ism_account_info.key != &expected_inbox_key {
            return Err(ProgramError::InvalidArgument);
        }
        if routing_ism_account_info.owner != program_id {
            return Err(ProgramError::IllegalOwner);
        }

        Ok(*routing_ism)
    }
}

impl AccessControl for RoutingIsm {
    fn owner(&self) -> Option<&Pubkey> {
        self.owner.as_ref()
    }

    fn set_owner(&mut self, owner: Option<Pubkey>) -> Result<(), ProgramError> {
        self.owner = owner;
        Ok(())
    }
}
