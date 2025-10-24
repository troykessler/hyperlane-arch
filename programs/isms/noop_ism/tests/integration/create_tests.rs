use arch_sdk::{Status};
use hyperlane_arch_utils::types::IsmTypes;
use hyperlane_arch_noop_ism::instructions::create::ReqCreate;
use hyperlane_arch_noop_ism::state::noop_ism::{NoopIsmAccount};

use crate::common::{create_noop_ism, CTX};

/*
 * Test Methods:
 * - create_one_noop_ism
 * - create_one_noop_ism_with_same_id
 * - create_multiple_noop_isms
 */

#[test]
fn create_one_noop_ism() {
    // ARRANGE
    let noop_ism_id = CTX.generate_random_id();

    // ACT
    let noop_ism_pubkey = create_noop_ism(ReqCreate {
        ism_id: noop_ism_id,
    }, Status::Processed);

    // ASSERT
    let noop_ism_info = CTX.client.read_account_info(noop_ism_pubkey).unwrap();
    let noop_ism_data = NoopIsmAccount::fetch(&mut noop_ism_info.data.as_slice()).unwrap().into_inner();

    assert_eq!(noop_ism_data.noop_ism_id, noop_ism_id);
    assert_eq!(noop_ism_data.module_type, IsmTypes::Null);
}

#[test]
fn create_one_noop_ism_with_same_id() {
    // ARRANGE
    let noop_ism_id = CTX.generate_random_id();

    let _ = create_noop_ism(ReqCreate {
        ism_id: noop_ism_id,
    }, Status::Processed);

    // ACT & ASSERT
    let _ = create_noop_ism(ReqCreate {
        ism_id: noop_ism_id,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_noop_isms() {
    for (_, _) in (0..3).enumerate() {
        // ARRANGE
        let noop_ism_id = CTX.generate_random_id();

        // ACT
        let noop_ism_pubkey = create_noop_ism(ReqCreate {
            ism_id: noop_ism_id,
        }, Status::Processed);

        // ASSERT
        let noop_ism_info = CTX.client.read_account_info(noop_ism_pubkey).unwrap();
        let noop_ism_data = NoopIsmAccount::fetch(&mut noop_ism_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(noop_ism_data.noop_ism_id, noop_ism_id);
        assert_eq!(noop_ism_data.module_type, IsmTypes::Null);
    }
}