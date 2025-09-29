# WebCoin Testnet

This directory contains everything you need to run a local WebCoin testnet for development and testing purposes.

## Prerequisites

- Docker and Docker Compose
- Rust (if building from source)
- Git

## Quick Start with Docker

The easiest way to run a local testnet is using Docker Compose:

```bash
# Clone the repository (if you haven't already)
git clone https://github.com/yourusername/webcoin.git
cd webcoin/testnet

# Start the testnet
docker-compose up -d
```

This will start:
- A WebCoin node with JSON-RPC on port 8545
- A block explorer on port 3000
- A faucet on port 8080

## Manual Setup

### 1. Initialize the testnet

```bash
# Create data directory
mkdir -p data

# Initialize the testnet
./init.sh --data-dir ./data --chain-id webcoin-testnet-1
```

### 2. Start the node

```bash
./start.sh --data-dir ./data --log-level info
```

## Interacting with the Testnet

### JSON-RPC Endpoints

- **HTTP**: `http://localhost:8545`
- **WebSocket**: `ws://localhost:8546`

### Using the Faucet

To get test tokens, send a POST request to the faucet:

```bash
curl -X POST http://localhost:8080/faucet \
  -H "Content-Type: application/json" \
  -d '{"address": "0xYOUR_WALLET_ADDRESS"}'
```

### Block Explorer

Access the block explorer at: http://localhost:3000

## Configuration

Edit `config.toml` to customize the testnet configuration. Key options include:

- `network_id`: Network identifier
- `listen_addr`: P2P listening address
- `bootstrap_nodes`: List of bootstrap nodes
- `block_time`: Time between blocks in seconds
- `validator_set_size`: Number of validators
- `min_stake`: Minimum stake amount

## Adding Validators

To add more validators:

1. Generate a new validator key:
   ```bash
   webcoin-node keys add validator-2
   ```

2. Get the validator's address and pubkey

3. Add the validator to the genesis file:
   ```bash
   webcoin-node add-genesis-account [address] [stake] --home ./data
   webcoin-node add-genesis-validator [address] [pubkey] [stake] --home ./data
   ```

## Resetting the Testnet

To reset the testnet:

```bash
rm -rf data/
./init.sh
```

## Troubleshooting

### Common Issues

1. **Port conflicts**: Make sure ports 26656-26657, 8545-8546, 8080, and 3000 are available
2. **Permission issues**: Run with `sudo` if you encounter permission errors
3. **Docker issues**: Make sure Docker is running and you have sufficient permissions

### Viewing Logs

```bash
# For Docker
# Node logs
docker logs -f webcoin-node-1

# Faucet logs
docker logs -f webcoin-faucet

# For manual setup
tail -f data/node.log
```

## License

MIT
