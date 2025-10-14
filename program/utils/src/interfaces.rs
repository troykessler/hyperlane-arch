use borsh::{BorshDeserialize, BorshSerialize};

/// Instruction data for the verify ism instruction.
#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ReqIsmVerify {
    /// The metadata.
    pub metadata: Vec<u8>,
    /// The raw message.
    pub message: Vec<u8>,
}

/// Instructions that can be performed on the ISMs
#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq)]
pub enum IsmInstruction {
    Verify(ReqIsmVerify),
}