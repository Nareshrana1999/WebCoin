# Build stage
FROM rust:1.70 as builder

WORKDIR /usr/src/webcoin

# Copy source files
COPY . .

# Build the node
RUN cargo build --release --bin webcoin-node

# Build the faucet
WORKDIR /usr/src/webcoin/testnet/faucet
RUN cargo build --release

# Runtime stage
FROM debian:bullseye-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy binaries
COPY --from=builder /usr/src/webcoin/target/release/webcoin-node /usr/local/bin/
COPY --from=builder /usr/src/webcoin/testnet/faucet/target/release/faucet /usr/local/bin/

# Create data directory
RUN mkdir -p /webcoin/data

# Expose ports
# - 26656: P2P
# - 26657: RPC
# - 8545: JSON-RPC
# - 8546: WebSocket
# - 8080: Faucet
EXPOSE 26656 26657 8545 8546 8080

# Set default command
WORKDIR /webcoin
CMD ["webcoin-node", "start"]
