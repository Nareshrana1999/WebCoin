WebCoin (WEB)
================

Prototype scaffold for WebCoin: AI-enhanced PoS blockchain with zero-fee P2P transfers and EVM-compatible contracts.

Getting Started
---------------

- Rust core
  - Install Rust (rustup)
  - Build: `cargo build`
- Node API
  - `cd src/api`
  - `npm install`
  - Dev: `npm run dev`
  - Build: `npm run build && npm start`
- Solidity
  - Open `src/contracts/WebCoin.sol` in Remix

Structure
---------

- `src/core/`: Rust crate for blocks/transactions and hashing
- `src/api/`: TypeScript Express API (health, transfer stub)
- `src/contracts/`: Solidity token stub with 0.1% burn
- `src/crypto/`: (removed) previously held a placeholder; Rust `sha2` is used
- `docs/`: Specs
- `tests/`: TBD
- `src/wallet/`: Advanced React wallet (Vite + TS)

License
-------

MIT

CLI and API Integration
-----------------------

- Build Rust workspace once: `cargo build`
- Run API and have it call the Rust CLI:
  - Terminal 1: `cd src/api && npm install && npm run dev`
  - POST `/transfer` with `{ from, to, amount:"1", nonce }` triggers a `cargo run -p webcoin-cli` validation.

Prebuilt CLI binary (faster)
----------------------------

- Build release binary: `cargo build --release -p webcoin-cli`
- Set `WEB_CLI_BIN` to the binary path (Windows example):
  - PowerShell: `$Env:WEB_CLI_BIN="..\..\target\release\webcoin-cli.exe"`
- Start API: `npm run dev`
- API will use the binary instead of spawning `cargo run`.

Balances API
------------

- Seed balances: `alice=1_000_000`, `bob=0`
- GET `/balance/:addr` -> `{ address, balance }`
- POST `/transfer` moves balance from `from` to `to` on success and returns updated balances.

Signatures and Nonces
---------------------

- Optional fields on `/transfer`: `signature` (hex ed25519), `public_key` (hex)
- Nonce must equal the expected next nonce for `from` or the request is rejected.

Docker
------

- Build and run via docker-compose:
  - `docker compose build`
  - `docker compose up`

Load Test
---------

- With API running: `cd src/api && npm run loadtest` (env: `C=50 N=1000`)

Chain & Mempool
---------------

- View mempool size: GET `/mempool`
- Produce a block from mempool: POST `/produce-block` (demo)

Chain Persistence & Queries
---------------------------

- Chain persisted to `data/chain.json`
- Get tip: GET `/chain/tip`
- Get block by height: GET `/block/height/:h`
- Get block by hash: GET `/block/hash/:hash`

Keygen and Signing
------------------

- Rust CLI:
  - Generate key: `echo '{"op":"GenerateKey"}' | cargo run -q -p webcoin-cli`
  - Sign tx: `echo '{"op":"SignTx","from":"alice","to":"bob","amount":1,"nonce":0,"secret_key":"<hex>"}' | cargo run -q -p webcoin-cli`
- TypeScript helper:
  - `import { generateKeyPair, signTransfer } from './src/sign'`
  - Use to sign client-side before POST `/transfer` with `signature` and `public_key`.

Wallet
------

- `cd src/wallet && npm install && npm run dev`
- Generates keys, signs transactions, views balance/mempool, and produces blocks.

Releases
--------

- Tag a version to trigger release: `git tag v0.1.0 && git push origin v0.1.0`
- GitHub Actions builds CLI binaries (Windows/Linux/macOS) and attaches to the Release.

Rate Limiting & Persistence
---------------------------
- CORS allowlist: set `ALLOWED_ORIGINS` env (comma-separated origins). `*` allows all.
- API keys: set `API_KEYS` env (comma-separated). Use `X-API-Key` header.

- API rate limit: 120 req/min/window (tune in `src/api/src/index.ts`)
- Balances/nonces persisted to `data/*.json` with crash-safe writes.


