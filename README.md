# Hyperlane Arch

## Project Structure

* program -> hyperlane contracts in ArchVM
* deploy -> rust script to deploy hyperlane contracts
* client -> typescript SDK to interact with deployed hyperlane contracts

## Deploy and interact with contracts on local network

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
# Start local development environment
arch-cli orchestrate start

# Verify services are running
arch-cli orchestrate validator-status
arch-cli get-block-height
```

Checkout and build contracts

```bash
cd program
cargo build-sbf
```

Deploy contracts

```bash
cd ../deploy
cargo run
```

This script should yield a Program Account address, paste it in the `client/src/index.ts` file and run

```bash
cd ../client
yarn install
yarn build
yarn node dist/index.js
```

Stop local network

```bash
arch-cli orchestrate stop
```

Reset local network

```bash
arch-cli orchestrate reset
```
