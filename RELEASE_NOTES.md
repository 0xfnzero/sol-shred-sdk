# sol-shred-sdk v8.0.0

December 14, 2026.

## Changes

Decode the official Meteora Alpha Vault outer `deposit` instruction into `MeteoraAlphaVaultDepositInstruction`, exposing its ten named accounts, `max_amount`, and transaction metadata. Support event/protocol filters, static keys and caller-resolved ALT keys. SOL wrapping is not a deposit request. No RPC is added to the hot path.

## Migration

Handle `Protocol::MeteoraAlphaVault` in exhaustive matches. New enum variants are appended to preserve existing serialization ordinals. This major release adds a variant to the exhaustive public Protocol enum.

These events describe unconfirmed instructions, not successful `EscrowDeposit` executions. `max_amount` is an input budget in raw token units. Hidden third-party CPI calls and actual deposited amounts cannot be recovered from Shred data. The default parser requires resolved accounts; provide a local ALT cache for v0 transactions. Use sol-parser-sdk 0.13.0 / solana-streamer-sdk 8.0.0 execution events for confirmed accounting.

## Validation

Synthetic wire tests cover deposit accounts, u64 limits, SOL wrapping, repeated requests, filters, malformed instructions and resolved/unresolved ALT keys. No live mainnet Alpha Vault deposit was captured or broadcast.

---

# sol-shred-sdk v7.0.0

Released November 3, 2026.

## Changes

Remove parse-status types and fields; preserve wrapper provenance. Add ShredStream x-token authentication and expanded ALT resolver context. Preserve Pump.fun creation transaction versions and ALT account keys. Synchronize native replay examples and downstream API semantics. No RPC is added to parsing.

## Migration

Remove TradeParseStatus / PumpFunParseStatus / parse_status usage. Update custom resolver callbacks and initialize new event/config fields; use constructors or Default where available. This release changes public Rust APIs and therefore increments the major version.

## Validation

Library regressions, captured creation transactions and multi-hop parsing tests passed. Live provider subscriptions were not exercised.
