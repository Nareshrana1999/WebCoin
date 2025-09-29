Architecture Overview
=====================

Layers:
- Base: libp2p networking, IPFS storage hooks
- Consensus: AI-PoS (placeholder)
- Scaling: sharding, ZK-rollups (future)
- Application: eWASM smart contracts, ERC-20/721/1155 equivalents

Components in this repo:
- `src/core`: Rust crate with blocks/transactions and hashing utilities
- `src/api`: Node/TS API for wallet-like endpoints
- `src/contracts`: Solidity token stub (0.1% burn)
- `src/crypto`: C++ placeholder for cryptography


