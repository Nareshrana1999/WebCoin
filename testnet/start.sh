#!/bin/bash

# WebCoin Testnet Start Script
# This script starts a WebCoin testnet node

set -e

# Default values
DATA_DIR="./data"
CONFIG_FILE="./config.toml"
LOG_LEVEL="info"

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
        --log-level)
        LOG_LEVEL="$2"
        shift
        shift
        ;;
        *)
        echo "Unknown argument: $1"
        exit 1
        ;;
    esac
done

# Check if data directory exists
if [ ! -d "$DATA_DIR" ]; then
    echo "Error: Data directory $DATA_DIR does not exist. Please run init.sh first."
    exit 1
fi

# Start the node
echo "Starting WebCoin testnet node..."
RUST_LOG="webcoin_node=$LOGLEVEL,p2p=$LOG_LEVEL" \
webcoin-node start \
    --home "$DATA_DIR" \
    --rpc.laddr "tcp://0.0.0.0:26657" \
    --p2p.laddr "tcp://0.0.0.0:26656" \
    --consensus.create_empty_blocks=true \
    --log_level "$LOG_LEVEL"
