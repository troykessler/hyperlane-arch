#[path = "common/mod.rs"]
mod common;

#[path = "integration/create_tests.rs"]
mod create_tests;
#[path = "integration/set_default_ism_tests.rs"]
mod set_default_ism_tests;
#[path = "integration/set_default_hook_tests.rs"]
mod set_default_hook_tests;
#[path = "integration/set_required_hook_tests.rs"]
mod set_required_hook_tests;
#[path = "integration/transfer_ownership_tests.rs"]
mod transfer_ownership_tests;
#[path = "integration/renounce_ownership_tests.rs"]
mod renounce_ownership_tests;
#[path = "integration/dispatch_tests.rs"]
mod dispatch_tests;