#!/bin/bash

# WebCoin Testnet Initialization Script
# This script sets up a local testnet with the specified configuration

set -e

# Default values
DATA_DIR="./data"
CONFIG_FILE="./config.toml"
GENESIS_FILE="./genesis.json"
CHAIN_ID="webcoin-testnet-1"
DENOM="aweb"  # atomic web (1 WEB = 1,000,000 aweb)

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    key="$1"
    case $key in
        --data-dir)
        DATA_DIR="$2"
        shift
        shift
        ;;
        --config)
        CONFIG_FILE="$2"
        shift
        shift
        ;;
        --chain-id)
        CHAIN_ID="$2"
        shift
        shift
        ;;
        *)
        echo "Unknown argument: $1"
        exit 1
        ;;
    escacd ..
done

# Create data directory if it doesn't exist
mkdir -p "$DATA_DIR"

# Initialize the blockchain
echo "Initializing WebCoin testnet..."
webcoin-node init --home "$DATA_DIR" --chain-id "$CHAIN_ID"

# Copy config file if it exists
if [ -f "$CONFIG_FILE" ]; then
    echo "Copying config file..."
    cp "$CONFIG_FILE" "$DATA_DIR/config/config.toml"
fi

# Create genesis file if it doesn't exist
if [ ! -f "$GENESIS_FILE" ]; then
    echo "Creating genesis file..."
    cat > "$GENESIS_FILE" <<- EOM
{
  "genesis_time": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "chain_id": "$CHAIN_ID",
  "consensus_params": {
    "block": {
      "max_bytes": "22020096",
      "max_gas": "-1",
      "time_iota_ms": "1000"
    },
    "evidence": {
      "max_age_num_blocks": "100000",
      "max_age_duration": "172800000000000"
    },
    "validator": {
      "pub_key_types": ["ed25519"]
    }
  },
  "validators": [
    {
      "address": "7E5F4552091A69125D5DFCB7B8C2659029395BDF",
      "pub_key": {
        "type": "tendermint/PubKeyEd25519",
        "value": "c9e5a8086c4f0a5f838d3daf037e6a4e9c9f1a4f7e7d8e6f4d3c2b1a0f9e8d7c6b5a4938271605f4e3d2c1b0a09080706050403020100"
      },
      "power": "1000000000",
      "name": "validator-1"
    }
  ],
  "app_hash": ""
}
EOM
fi

# Copy genesis file
cp "$GENESIS_FILE" "$DATA_DIR/config/genesis.json"

echo "Testnet initialized successfully in $DATA_DIR"
echo "To start the node, run: webcoin-node start --home $DATA_DIR"
