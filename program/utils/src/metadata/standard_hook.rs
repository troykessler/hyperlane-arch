use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Clone, Eq, PartialEq, Hash, Debug)]
pub struct StandardHookMetadata {
    pub gas_limit: u128,
    pub custom_bytes: Option<Vec<u8>>,
}