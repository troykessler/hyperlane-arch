# Hyperlane Arch

## Project Structure

- programs -> hyperlane contracts in ArchVM(WIP)
- client -> typescript SDK to interact with deployed hyperlane contracts (WIP)

## Build programs

All programs are organized in a workspace, that means that all programs can be build
and tested at once although they live in separate packages. To build all programs at once
run the following.

```bash
cd programs
cargo build-sbf --no-default-features
```

The compiled programs can be found under `targets/sbpf-solana-solana/release/hyperlane_arch_**.so`

## Run tests

Make sure to install prerequisites: https://book.arch.network/getting-started/quick-start.html#prerequisites

Create configuration profile

```bash
# Create a profile for local development
arch-cli config create-profile local \
    --bitcoin-node-endpoint http://127.0.0.1:18443 \
    --bitcoin-node-username bitcoin \
    --bitcoin-node-password bitcoinpass \
    --bitcoin-network regtest \
    --arch-node-url http://localhost:9002 \
    --titan-url http://127.0.0.1:3030

# Set as default profile
arch-cli config set-default-profile local
```

Start local environment

```bash
arch-cli orchestrate start
```

Run tests (only runs integration tests)

```bash
cd programs
cargo test --test '*' -- --show-output
```

Stop local network after testing

```bash
arch-cli orchestrate stop
```

Reset local network (optional)

```bash
arch-cli orchestrate reset
```
