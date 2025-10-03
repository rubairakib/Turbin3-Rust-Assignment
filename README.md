
# Solana Rust Wallet Utilities

This project provides Rust-based utilities using Solana SDK.
It demonstrates how to generate wallets, convert between formats, request airdrops, transfer SOL, and interact with custom programs on Solana Devnet.

The code is structured as unit tests (`#[test]`), but each test function acts as a **standalone example** for different Solana operations.  

Features provided in this crate:
-Utilities for creating fresh keypairs and converting between different key formats
-Requesting airdrops on the Solana Devnet
-Transfer SOL between accounts
-Interacting with the Turbin3 prerequisite on-chain program

Repository layout:
- `Cargo.toml` – contains all the packages details
- `src/lib.rs` – contains all the core logic
- `dev-wallet.json` – local developer wallet used for claiming airdrops and transfers (ignored)
- `Turbin3-wallet.json` – Turbin3-wallet Address (ignored)

Dependencies (see `Cargo.toml`):
- `solana-client = 3.0.3`
- `solana-sdk = 3.0.0`
- `solana-program = 3.0.0`
- `solana-system-interface = 2.0.0`
- `bs58 = 0.5.1`

## RPC configuration
The tests use:
```rust
const RPC_URL: &str = "https://api.devnet.solana.com";
```


