use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate;
use hyperlane_arch_utils::interfaces::{ReqQuoteDispatch};
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};

use crate::common::{create_merkle_tree_hook, quote_dispatch, CTX};

/*
 * Test Methods:
 * - quote_dispatch_message
 */

#[test]
fn quote_dispatch_message() {
    // ARRANGE
    let merkle_tree_hook_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

    let _ = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Processed);

    // ACT
    quote_dispatch(merkle_tree_hook_id, ReqQuoteDispatch {
        message: HyperlaneMessage::new(0, 11, Bytes32::default(), 22, Bytes32::default(), Vec::new()),
        metadata: None,
    }, Status::Processed);

    // ASSERT
    // TODO: how to assert that return data returns 0?
}