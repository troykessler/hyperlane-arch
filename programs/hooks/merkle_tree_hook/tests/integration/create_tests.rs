use arch_sdk::{generate_new_keypair, Status};
use hyperlane_arch_merkle_tree_hook::instructions::create::ReqCreate;
use hyperlane_arch_merkle_tree_hook::state::merkle_tree_hook::{MerkleTreeHookAccount};
use hyperlane_arch_utils::types::HookTypes;

use crate::common::{create_merkle_tree_hook, CTX};

/*
 * Test Methods:
 * - create_one_merkle_tree_hook
 * - create_one_merkle_tree_hook_with_same_id
 * - create_multiple_merkle_tree_hooks
 */

#[test]
fn create_one_merkle_tree_hook() {
    // ARRANGE
    let merkle_tree_hook_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

    // ACT
    let merkle_tree_hook_pubkey = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Processed);

    // ASSERT
    let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
    let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

    let empty_root = "27ae5ba08d7291c96c8cbddcc148bf48a6d68c7974b94356f53754ef6171d757".to_string();

    assert_eq!(merkle_tree_hook_data.merkle_tree_hook_id, merkle_tree_hook_id);
    assert_eq!(hex::encode(merkle_tree_hook_data.merkle_tree.root()), empty_root);
    assert_eq!(merkle_tree_hook_data.mailbox_id, mailbox_id);
    assert_eq!(merkle_tree_hook_data.hook_type, HookTypes::MERKLETREE);
}

#[test]
fn create_one_merkle_tree_hook_with_same_id() {
    // ARRANGE
    let merkle_tree_hook_id = CTX.generate_random_id();
    let mailbox_id = CTX.generate_random_id();
    let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

    let _ = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Processed);

    // ACT & ASSERT
    let _ = create_merkle_tree_hook(ReqCreate {
        merkle_tree_hook_id,
        mailbox_id,
        mailbox_program_id,
    }, Status::Failed("Error processing Instruction 0, error: instruction requires an uninitialized account".to_string()));
}

#[test]
fn create_multiple_merkle_tree_hooks() {
    for _ in 0..3 {
        // ARRANGE
        let merkle_tree_hook_id = CTX.generate_random_id();
        let mailbox_id = CTX.generate_random_id();
        let (_, mailbox_program_id, _) = generate_new_keypair(CTX.config.network);

        // ACT
        let merkle_tree_hook_pubkey = create_merkle_tree_hook(ReqCreate {
            merkle_tree_hook_id,
            mailbox_id,
            mailbox_program_id,
        }, Status::Processed);

        // ASSERT
        let merkle_tree_hook_info = CTX.client.read_account_info(merkle_tree_hook_pubkey).unwrap();
        let merkle_tree_hook_data = MerkleTreeHookAccount::fetch(&mut merkle_tree_hook_info.data.as_slice()).unwrap().into_inner();

        let empty_root = "27ae5ba08d7291c96c8cbddcc148bf48a6d68c7974b94356f53754ef6171d757".to_string();

        assert_eq!(merkle_tree_hook_data.merkle_tree_hook_id, merkle_tree_hook_id);
        assert_eq!(hex::encode(merkle_tree_hook_data.merkle_tree.root()), empty_root);
        assert_eq!(merkle_tree_hook_data.mailbox_id, mailbox_id);
        assert_eq!(merkle_tree_hook_data.hook_type, HookTypes::MERKLETREE);
    }
}
