/// PDA seeds for ISM accounts.
#[macro_export]
macro_rules! ism_pda_seeds {
    ($ism_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"ism",
            b"-",
            $ism_id.as_ref(),
        ]
    }};

    ($ism_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"ism",
            b"-",
            $ism_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}

/// PDA seeds for Hook accounts.
#[macro_export]
macro_rules! hook_pda_seeds {
    ($hook_id:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"hook",
            b"-",
            $hook_id.as_ref(),
        ]
    }};

    ($hook_id:expr, $bump_seed:expr) => {{
        &[
            b"hyperlane",
            b"-",
            b"hook",
            b"-",
            $hook_id.as_ref(),
            &[$bump_seed],
        ]
    }};
}