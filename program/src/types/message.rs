use arch_program::pubkey::Pubkey;
use arch_program::hashing_functions::Hash;
use borsh::{BorshDeserialize, BorshSerialize};

pub const MESSAGE_VERSION: u8 = 3;

/// A Stamped message that has been committed at some nonce
pub type RawHyperlaneMessage = Vec<u8>;

#[derive(BorshSerialize, BorshDeserialize, Clone, Eq, PartialEq, Hash, PartialOrd, Ord, Copy, Default, Debug)]
pub struct Bytes32([u8; 32]);

impl Bytes32 {
  /// Returns a zeroed out Bytes32
  pub fn zero() -> Self {
    Bytes32([0u8; 32])
  }
}

impl From<Pubkey> for Bytes32 {
  fn from(value: Pubkey) -> Self {
    Bytes32(value.serialize())
  }
}

impl From<Hash> for Bytes32 {
  fn from(value: Hash) -> Self {
    Bytes32(value.to_bytes())
  }
}

impl From<Bytes32> for Hash {
  fn from(value: Bytes32) -> Self {
    Hash(value.0)
  }
}

impl From<[u8; 32]> for Bytes32 {
  fn from(bytes: [u8; 32]) -> Self {
    Bytes32(bytes)
  }
}

impl From<&[u8; 32]> for Bytes32 {
  fn from(bytes: &[u8; 32]) -> Self {
    Bytes32(*bytes)
  }
}

impl From<&[u8]> for Bytes32 {
  fn from(bytes: &[u8]) -> Self {
    let bytes: [u8; 32] = bytes.try_into().expect("Unable to parse bytes to bytes32");

    Bytes32(bytes)
  }
}

impl AsRef<[u8]> for Bytes32 {
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl From<Bytes32> for Pubkey {
  fn from(bytes: Bytes32) -> Self {
    Pubkey::new_from_array(bytes.0)
  }
}
