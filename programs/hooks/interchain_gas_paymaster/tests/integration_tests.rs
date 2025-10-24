#[path = "common/mod.rs"]
mod common;

#[path = "integration/create_tests.rs"]
mod create_tests;
#[path = "integration/set_beneficiary_tests.rs"]
mod set_beneficiary_tests;
#[path = "integration/set_destination_gas_configs_tests.rs"]
mod set_destination_gas_configs_tests;
#[path = "integration/transfer_ownership_tests.rs"]
mod transfer_ownership_tests;
#[path = "integration/renounce_ownership_tests.rs"]
mod renounce_ownership_tests;
#[path = "integration/pay_for_gas_tests.rs"]
mod pay_for_gas_tests;
#[path = "integration/claim_tests.rs"]
mod claim_tests;

// TODO: write tests for remaining instructions
// - remove_destination_gas_configs
// - post_dispatch
// - quote_dispatch