# Solami SDK Examples

Examples for the [Solami SDK](https://crates.io/crates/solami) — a Rust client for [solami.fast](https://solami.fast) Solana infrastructure.

## Solami FastLand (SWQOS)

Solami FastLand is Solami's transaction landing service that uses QUIC connections to staked validators, giving your transactions priority access to the leader's TPU. This significantly improves transaction landing rates compared to standard RPC submission.

### How it works

1. Your transaction is sent over QUIC to Solami's staked validator network
2. Staked validators have priority scheduling on the leader — transactions from staked connections are processed before unstaked ones
3. Solami routes to multiple validators simultaneously for redundancy

### When to use SWQOS

- **Time-sensitive transactions** — arbitrage, liquidations, NFT mints
- **High-congestion periods** — when standard RPC transactions are getting dropped
- **Any transaction where landing reliability matters**

### SWQOS vs RPC

| | RPC | SWQOS |
|---|---|---|
| Method | `send_and_confirm_transaction` | `land_transaction` |
| Builder | `solami::from_env().build()` | `solami::from_env().build_with_swqos()` |
| Tip required | No | Yes (min 0.0001 SOL) |
| Landing rate | Standard | Higher priority via staked QUIC |

### Tip instruction

SWQOS transactions must include a tip instruction. Use `solami::build_tip_ix` to create one:

```rust
let tip_ix = solami::build_tip_ix(&payer.pubkey(), 0.0001); // tip in SOL
```

The minimum tip is 0.0001 SOL. Higher tips will improve landing rates during congestion.

## Setup

```bash
cp .env.example .env
# fill in your keys
```

## Examples

```bash
# Send transaction via SWQOS (staked QUIC, requires tip)
cargo run --example send_swqos_transaction

# Send transaction via standard RPC
cargo run --example send_rpc_transaction

# Check SOL balance
cargo run --example get_balance

# Fetch account data
cargo run --example get_account_info

# Stream slot updates via WebSocket
cargo run --example subscribe_websocket_slots

# Stream program logs via WebSocket
cargo run --example subscribe_websocket_logs

# Stream slot updates via gRPC
cargo run --example grpc_subscribe_slots

# Stream transactions via gRPC
cargo run --example grpc_subscribe_transactions
```
