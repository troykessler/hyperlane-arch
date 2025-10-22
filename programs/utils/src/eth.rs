use crate::message::{Bytes32};
use arch_program::hashing_functions::{Hash,HASH_BYTES,keccak256};
use arch_program::sol_secp256k1_recover::{secp256k1_recover, Secp256k1RecoverError};
use borsh::{BorshDeserialize, BorshSerialize};

pub const ETH_ADDRESS_BYTES: usize = 20;

#[derive(BorshDeserialize, BorshSerialize, Debug, Clone, PartialEq, Eq, Copy, Hash, PartialOrd, Ord, Default)]
pub struct EthAddress([u8; ETH_ADDRESS_BYTES]);

impl From<Hash> for EthAddress {
  fn from(value: Hash) -> Self {
    let bytes = value.to_bytes();
    EthAddress(bytes[HASH_BYTES-ETH_ADDRESS_BYTES..HASH_BYTES].try_into().unwrap())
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

/// An ECDSA signature with a recovery ID.
/// Signature recovery functions expect a 64 byte serialized r & s value and a 1 byte recovery ID
/// that is either 0 or 1.
/// This type is used to deserialize a 65 byte signature & allow easy recovery of the Ethereum
/// address signer.
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct Secp256k1Signature {
  pub serialized_rs: [u8; 64],
  pub recovery_id: u8,
}

/// Errors relating to an Secp256k1Signature
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Secp256k1SignatureError {
  InvalidLength,
  InvalidRecoveryId,
}

impl Secp256k1Signature {
  /// Deserializes a 65 byte signature into an Secp256k1Signature.
  /// The recovery ID, i.e. the `v` value, must be 0, 1, 27, or 28.
  /// If it is 27 or 28, it's normalized to 0 or 1, which is what's required
  /// by the secp256k1_recover function.
  pub fn from_bytes(bytes: &[u8]) -> Result<Self, Secp256k1SignatureError> {
    if bytes.len() != 65 {
      return Err(Secp256k1SignatureError::InvalidLength);
    }

    let mut serialized_rs = [0u8; 64];
    serialized_rs.copy_from_slice(&bytes[..64]);

    let mut recovery_id = bytes[64];
    if recovery_id == 27 || recovery_id == 28 {
      recovery_id -= 27;
    }

    // Recovery ID must be 0 or 1
    if recovery_id > 1 {
      return Err(Secp256k1SignatureError::InvalidRecoveryId);
    }

    Ok(Self {
      serialized_rs,
      recovery_id,
    })
  }

  /// Serializes the signature into a 65 byte array.
  #[allow(dead_code)]
  pub fn as_fixed_bytes(&self) -> [u8; 65] {
    let mut bytes = [0u8; 65];
    bytes[..64].copy_from_slice(&self.serialized_rs[..]);
    bytes[64] = self.recovery_id;
    bytes
  }

  /// Recovers the Ethereum address of the signer of the signed message hash.
  pub fn secp256k1_recover_ethereum_address(
    &self,
    hash: &Hash,
  ) -> Result<EthAddress, Secp256k1RecoverError> {
    let public_key = secp256k1_recover(hash.as_ref(), self.recovery_id, self.serialized_rs.as_slice())?;
    Ok(EthAddress::from(keccak256(public_key.to_bytes().as_ref())))
  }
}

pub fn verify_multisig(
  digest: Hash,
  signatures: &[Secp256k1Signature],
  validators: &[EthAddress],
  threshold: usize,
) -> bool {
  let mut validator_index = 0usize;
  let validator_count = validators.len();

  for i in 0..threshold {
    let signature = signatures
        .get(i)
        .unwrap_or_else(|| panic!("Multisig: unable to get signature at {}", i));

    let signer = signature.secp256k1_recover_ethereum_address(&digest).unwrap();

    while validator_index < validator_count && signer != validators[validator_index] {
      validator_index += 1;
    }

    if validator_index >= validator_count {
      panic!("Multisig: threshold not reached")
    }

    validator_index += 1;
  }

  true
}
