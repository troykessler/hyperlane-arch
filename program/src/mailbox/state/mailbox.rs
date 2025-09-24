use arch_program::pubkey::Pubkey;
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub struct MailboxAccount {
    pub local_domain: u32,
    
    pub default_ism: Option<Pubkey>,
    
    pub bump: u8,
}

impl MailboxAccount {
    pub const SIZE: usize = 4 + 32 + 1;

    pub const SEED_PREFIX: &'static str = "mailbox";

    pub fn new(local_domain: u32, bump: u8) -> Self {
        Self {
            local_domain,
            default_ism: None,
            bump
        }
    }
}
