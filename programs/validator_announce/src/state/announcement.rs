use borsh::{BorshDeserialize, BorshSerialize};
use hyperlane_arch_utils::accounts::{AccountData, SizedData};

pub type AnnouncementAccount = AccountData<Announcement>;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq, Default)]
pub struct Announcement {}

impl SizedData for Announcement {
    fn size(&self) -> usize {
        0
    }
}

/// PDA seeds for the ValidatorAnnounce account.
#[macro_export]
macro_rules! announcement_pda_seeds {
    ($validator_announce_id:expr, $announcement_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"announcement",
            b"-",
            $validator_announce_id.as_ref(),
            $announcement_id.as_ref(),
        ]
    }};

    ($validator_announce_id:expr, $announcement_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"announcement",
            b"-",
            $validator_announce_id.as_ref(),
            $announcement_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}
