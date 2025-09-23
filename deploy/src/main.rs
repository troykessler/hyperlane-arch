use arch_program::bpf_loader::LoaderState;

use arch_sdk::{
  generate_new_keypair, with_secret_key_file,
  ArchRpcClient, Config, ProgramDeployer,
};

use std::fs;

fn main() {
  let config = Config::localnet();
  let client = ArchRpcClient::new(&config);

  let (program_keypair, _) =
      with_secret_key_file(".program.json").expect("getting caller info should not fail");

  let (authority_keypair, _, _) = generate_new_keypair(config.network);

  client
      .create_and_fund_account_with_faucet(&authority_keypair)
      .unwrap();

  let deployer = ProgramDeployer::new(&config);

  let program_pubkey = deployer
      .try_deploy_program(
        "Mailbox Program".to_string(),
        program_keypair,
        authority_keypair,
        &"../program/target/sbpf-solana-solana/release/hyperlane_arch.so".to_string(),
      )
      .unwrap();

  let program_account_info = client
      .read_account_info(program_pubkey)
      .expect("read account info should not fail");

  let elf = fs::read("../program/target/sbpf-solana-solana/release/hyperlane_arch.so")
      .expect("elf path should be available");

  assert_eq!(program_account_info.data[LoaderState::program_data_offset()..], elf);

  assert!(program_account_info.is_executable);

  println!("Program Account: {}", program_pubkey.to_string())
}
