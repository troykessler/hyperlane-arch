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