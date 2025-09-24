use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MailboxAccount {
    pub local_domain: u32,
}

impl MailboxAccount {
    pub const SIZE: usize = 8;

    pub fn new(local_domain: u32) -> Self {
        Self {
            local_domain,
        }
    }
}