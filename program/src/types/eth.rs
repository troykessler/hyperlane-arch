use crate::types::message::{Bytes32};
use arch_program::hashing_functions::{Hash,HASH_BYTES,keccak256};
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Debug, Clone, PartialEq, Eq, Copy, Hash, PartialOrd, Ord)]
pub struct EthAddress([u8; Self::LENGTH]);

impl EthAddress {
  pub const LENGTH: usize = 20;
}

impl From<Hash> for EthAddress {
  fn from(value: Hash) -> Self {
    let bytes = value.to_bytes();
    EthAddress(bytes[HASH_BYTES-Self::LENGTH..HASH_BYTES].try_into().unwrap())
  }
}

impl From<[u8; 20]> for EthAddress {
  fn from(value: [u8; 20]) -> Self {
    EthAddress(value)
  }
}

impl AsRef<[u8]> for EthAddress {
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

pub fn hash_concat(left: impl AsRef<[u8]>, right: impl AsRef<[u8]>) -> Hash {
  let mut bytes = left.as_ref().to_vec();
  bytes.extend(right.as_ref());

  keccak256(bytes.as_slice())
}

pub fn eth_hash(msg: &[u8]) -> Hash {
  let prefix = format!("\x19Ethereum Signed Message:\n{}", msg.len());
  let mut bytes: Vec<_> = prefix.into_bytes();
  bytes.extend(msg);
  keccak256(bytes.as_slice())
}

pub fn domain_hash(local_domain: u32, address: &[u8]) -> Hash {
  let mut bytes = local_domain.to_be_bytes().to_vec();
  bytes.extend(address);
  bytes.extend("HYPERLANE".as_bytes());
  keccak256(bytes.as_slice())
}

pub fn announcement_domain_hash(local_domain: u32, address: &[u8]) -> Hash {
  let mut bytes = local_domain.to_be_bytes().to_vec();
  bytes.extend(address);
  bytes.extend("HYPERLANE_ANNOUNCEMENT".as_bytes());
  keccak256(bytes.as_slice())
}

pub fn announcement_digest(
  storage_location: &str,
  local_domain: u32,
  mailbox_address: Bytes32,
) -> Hash {
  let mut domain_hash = announcement_domain_hash(local_domain, mailbox_address.as_ref()).to_bytes().to_vec();
  domain_hash.extend(storage_location.as_bytes());

  eth_hash(keccak256(domain_hash.as_slice()).as_ref())
}
