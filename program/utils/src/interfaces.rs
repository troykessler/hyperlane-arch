use borsh::{BorshDeserialize, BorshSerialize};
use crate::message::HyperlaneMessage;
use crate::metadata::StandardHookMetadata;

/// Instruction data for the verify ism instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqIsmVerify {
    /// The metadata.
    pub metadata: Vec<u8>,
    /// The raw message.
    pub message: Vec<u8>,
}

/// Instructions that can be performed on all ISMs
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum IsmInstruction {
    Verify(ReqIsmVerify),
}

/// Instruction data for the post dispatch instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqPostDispatch {
    /// The hook metadata.
    pub metadata: Option<StandardHookMetadata>,
    /// The hyperlane message.
    pub message: HyperlaneMessage,
}

/// Instruction data for the quote dispatch instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqQuoteDispatch {
    /// The hook metadata.
    pub metadata: Option<StandardHookMetadata>,
    /// The hyperlane message.
    pub message: HyperlaneMessage,
}

/// Instructions that can be performed on all Hooks
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum HookInstruction {
    PostDispatch(ReqPostDispatch),
    QuoteDispatch(ReqQuoteDispatch),
}
