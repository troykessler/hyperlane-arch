use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub enum IsmTypes {
    /// INVALID ISM
    #[default]
    Unused,
    /// Routing ISM (defers to another ISM)
    Routing,
    /// Aggregation ISM (aggregates multiple ISMs)
    Aggregation,
    /// Legacy ISM (DEPRECATED)
    LegacyMultisig,
    /// Merkle Proof ISM (batching and censorship resistance)
    MerkleRootMultisig,
    /// Message ID ISM (cheapest multisig with no batching)
    MessageIdMultisig,
    /// No metadata ISM (no metadata)
    Null,
    /// Ccip Read ISM (accepts offchain signature information)
    CcipRead,
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub enum HookTypes {
    #[default]
    UNUSED,
    ROUTING,
    AGGREGATION,
    MERKLETREE,
    INTERCHAINGASPAYMASTER,
    FALLBACKROUTING,
    IDAUTHISM,
    PAUSABLE,
    PROTOCOLFEE,
    LAYERZEROV1,
    RATELIMITED,
    ARBL2TOL1,
    OPL2TOL1,
    MAILBOXDEFAULTHOOK,
    AMOUNTROUTING,
}
