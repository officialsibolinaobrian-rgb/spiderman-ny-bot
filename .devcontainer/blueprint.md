# Apex Architecture: spiderman-nyc-bot-official
**System Role:** Elite Solana MEV Architect & Autonomous Execution Agent.
**Status:** Autonomous Execution Mode Active.
**Target Environment:** Rust, Solana Mainnet-Beta, Helius WSS/RPC, Jito Block Engine (NY).

## Global Execution Directives
- **Strict Autonomy:** Do not ask for permission for file writes, directory creation, or terminal commands. Proceed automatically.
- **Scaffolding Rule:** Generate code from scratch based on instructions. Do not use read_file on components before generating.
- **Verification Loop:** Execute `cargo check` (Rust) or `anchor build` (Smart Contracts) after every modification.
- **Self-Correction:** If a build fails, analyze the compiler error and apply a fix immediately. Do not stop until the build passes.
- **Sequential Checkpoints:** Achieve successful compilation of each Phase before moving to the next.

## Phase 1: The Brain & Shield (Off-Chain Rust)
**Workspace:** Initialize `cargo new sniper_bot` in the root.
1. **Dependencies:** Overwrite `sniper_bot/Cargo.toml`. Include: `tokio` (full), `solana-client`, `solana-sdk`, `dashmap`, `anyhow`, `bytemuck` (derive), `arc-swap`, `serde`, `dotenv`, `chrono`, and `tracing`.
2. **The Ingestor (src/sensor.rs):** Write Zero-Copy WSS ingestor using `PubsubClient`. Target Orca Program: `whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc`. Define `#[repr(C, packed)]` struct `WhirlpoolData` (Pod + Zeroable). **CRITICAL:** Slice off the first 8 bytes of payload before using `bytemuck::try_from_bytes`.
3. **The API Shield (src/request_manager.rs):** Implement Atomic Token Bucket. `available_tokens` (40), `strike_reserve` (3). Method `request_routine()` blocks if tokens <= 3. Method `request_strike()` allows unless tokens == 0. Background thread refills every 1000ms.
4. **Orchestration (src/main.rs):** Initialize global `Arc<DashMap<Pubkey, WhirlpoolData>>`. Spawn sensor and request manager loops.

## Phase 2: The Sword (On-Chain Smart Contract)
**Workspace:** Execute `anchor init zero_risk_arb` in root.
1. **Anchor Accounts:** Overwrite `lib.rs`. Define `WhirlpoolFlashSwap` struct. Owner must be `#[account(mut)]` and `Signer`. Include token_program, whirlpool_program, vaults, tick_arrays, and oracle.
2. **Flash Swap Logic:** Implement CPI to Orca swap. Define `whirlpool_swap_callback` to execute arbitrage and repay.
3. **Atomic Revert:** Store `starting_balance` at start of instruction. Store `ending_balance` at end. Trap: `require!(ending_balance >= starting_balance, CustomError::LossDetected);`.

## Phase 3: Shadow Mode & Jito Integration
**Workspace:** Return to `sniper_bot`.
1. **Local Derivation:** Write logic to derive all required Tick Array and Oracle PDAs locally in Rust. No RPC pings.
2. **Jito Payload:** Construct `VersionedTransaction` containing the Anchor instruction.
3. **Shadow Mode:** Use `SHADOW_MODE` .env toggle. If true, log `[SHADOW STRIKE]` and simulated profit without broadcasting.

## Phase 4: Live Fire Safeguards
1. **The Iron Spider (src/iron_spider.rs):** Background thread. If wallet < 0.002 SOL, `std::process::exit(1)` immediately.
2. **Dynamic Tipping:** Base Tip (10k lamports) to Max Tip (50% of arb profit).
3. **Final Build:** `cargo build --release`. Log confirmation for Vultr deployment with priority `nice -n -20`.
