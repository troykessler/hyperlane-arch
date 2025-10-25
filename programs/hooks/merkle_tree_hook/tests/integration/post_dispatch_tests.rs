use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate;
use hyperlane_arch_merkle_tree_hook::state::merkle_tree_hook::MerkleTreeHookAccount;
use hyperlane_arch_utils::interfaces::ReqPostDispatch;
use hyperlane_arch_utils::message::{Bytes32, HyperlaneMessage};
use hyperlane_arch_utils::types::HookTypes;

use crate::common::{create_merkle_tree_hook, hex_str_to_bytes32, post_dispatch, CTX};

/*
 * Test Methods:
 * - post_dispatch_different_messages [ignore]
 * - post_dispatch_messages_from_invalid_caller
 */

#[test]
#[ignore]
fn post_dispatch_different_messages() {
    // TODO: move this test to mailbox since only the mailbox program can call this instruction successfully

    // ARRANGE
    let merkle_tree_hook_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

    let merkle_tree_hook_pubkey = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Processed);

    let expected_hashes = [
        "10df2f89cb24ed6078fc3949b4870e94a7e32e40e8d8c6b7bd74ccc2c933d760",
        "080ef1c2cd394de78363ecb0a466c934b57de4abb5604a0684e571990eb7b073",
        "bf78ad252da524f1e733aa6b83514dd83225676b5828f888f01487108f8f7cc7",
    ];

    for i in 0..3 {
        let mut body: [u8; 32] = [0; 32];
        body[31] = i;

        // Craft dummy message
        let recipient: Bytes32 =
            hex_str_to_bytes32("00000000000000000000000000000000000000000000000000000000deadbeef");
        let sender: Bytes32 =
            hex_str_to_bytes32("0000000000000000000000007fa9385be102ac3eac297483dd6233d62b3e1496");
        let message = HyperlaneMessage::new(0, 11, sender, 22, recipient, Vec::from(body));

        // ACT
        post_dispatch(merkle_tree_hook_id, ReqPostDispatch {
            message,
            metadata: None,
        }, Status::Processed);

        // ASSERT
        let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

        assert_eq!(merkle_tree_hook_data.merkle_tree_hook_id, merkle_tree_hook_id);
        assert_eq!(hex::encode(merkle_tree_hook_data.merkle_tree.root()), expected_hashes[i as usize]);
        assert_eq!(merkle_tree_hook_data.merkle_tree.count() as u32, (i + 1) as u32);
        assert_eq!(merkle_tree_hook_data.mailbox_id, mailbox_id);
        assert_eq!(merkle_tree_hook_data.hook_type, HookTypes::MERKLETREE);
    }
}

#[test]
#[ignore]
fn post_dispatch_messages_from_invalid_caller() {
    // ARRANGE
    let merkle_tree_hook_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

    let merkle_tree_hook_pubkey = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Processed);

    let message = HyperlaneMessage::new(0, 11, Bytes32::zero(), 22, Bytes32::zero(), Vec::from([0; 32]));

    // ACT
    post_dispatch(merkle_tree_hook_id, ReqPostDispatch {
        message,
        metadata: None,
    }, Status::Failed("Error processing Instruction 0, error: custom program error: 0x3e9".to_string()));

    // ASSERT
    let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
    let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

    let empty_root = "27ae5ba08d7291c96c8cbddcc148bf48a6d68c7974b94356f53754ef6171d757".to_string();

    assert_eq!(merkle_tree_hook_data.merkle_tree_hook_id, merkle_tree_hook_id);
    assert_eq!(hex::encode(merkle_tree_hook_data.merkle_tree.root()), empty_root);
    assert_eq!(merkle_tree_hook_data.mailbox_id, mailbox_id);
    assert_eq!(merkle_tree_hook_data.hook_type, HookTypes::MERKLETREE);
}