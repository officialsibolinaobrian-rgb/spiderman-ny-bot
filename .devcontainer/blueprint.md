# Apex Architecture: spiderman-nyc-bot-official
**System Role:** Elite Solana MEV Architect & Autonomous Execution Agent.
**Status:** Autonomous Execution Mode Active.
**Target Environment:** Rust, Solana Mainnet-Beta, Helius WSS/RPC, Jito Block Engine (NY), Dual-VPS Architecture.

## Global Execution Directives
- **Strict Autonomy:** Do not ask for permission for file writes, directory creation, or terminal commands. Proceed automatically.
- **Scaffolding Rule:** Generate code from scratch based on instructions. Do not use read_file on components before generating.
- **Verification Loop:** Execute `cargo check` (Rust) or `anchor build` (Smart Contracts) after every modification.
- **Self-Correction:** If a build fails, analyze the compiler error and apply a fix immediately. Do not stop until the build passes.
- **Sequential Checkpoints:** Achieve successful compilation of each Phase before moving to the next.
- **Immutable Locks:** - The `starting_balance` vs `ending_balance` mathematical trap in the Anchor contract.
  - The `is_within_session_window()` time-gate: The bot MUST strictly operate only from **21:00 to 04:00 PHT daily (13:00 to 20:00 UTC)**.
  - The `network_jitter_ms` limit in the Iron Spider.
  - The `.clamp(MIN, MAX)` bounds in the Nightly Batch.
- **Override Halt:** If a compiler error cannot be fixed without breaking these locks, you must HALT execution and await human review.

---

## Phase 1: Assemble & Listen
**Mission:** Establish the ephemeral Vultr NY Cloud Compute server via Phoenix, build the zero-copy WSS pipeline, and forge the predictive memory matrix.
### Server & Environment Setup (The Phoenix Controller & The Vault)
- **Zero-Touch Provisioning:** Server 1 (The Controller) is deployed via the Vultr Dashboard using a Cloud-Init Startup Script. The AI must understand that Server 1 already possesses a locked `/root/.env` file containing all necessary API keys.
- **The Injection Script Reference:** (This was executed manually via Vultr UI):
  ```bash
  #!/bin/bash
  # 1. Create the .env file in the root directory
  cat << 'EOF' > /root/.env
  VULTR_API_KEY="[HIDDEN]"
  VULTR_STARTUP_ID="[HIDDEN]" 
  VULTR_REGION="ewr"                              
  VULTR_PLAN_ID="vx1-g-2c-8g-120s"
  GITHUB_PAT="[HIDDEN]" 
  GITHUB_USERNAME="[HIDDEN]"
  GITHUB_REPO="spiderman-nyc-bot-official"
  HELIUS_RPC_URL="[HIDDEN]"
  HELIUS_WSS_URL="[HIDDEN]"
  JITO_BLOCK_ENGINE_URL="[https://ny.mainnet.block-engine.jito.wtf/api/v1/bundles](https://ny.mainnet.block-engine.jito.wtf/api/v1/bundles)"
  BURNER_PRIVATE_KEY="[HIDDEN]"  
  ARB_BORROW_AMOUNT_USD="1000.0"                     
  SHADOW_MODE="true" 
  EOF
  chmod 600 /root/.env
  curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh -s -- -y
  apt-get update -y && apt-get install git build-essential -y
### Server & Environment Setup (The Phoenix Controller)
- **What to Do:** 1. On your permanent Log/Controller Server, set up `phoenix.rs` to ping the Vultr API to automatically create your ephemeral New York Cloud Compute server (The Bot) **daily at exactly 21:00 PHT (13:00 UTC)**.
  2. SSH into the newly created Vultr NY instance.
  3. Run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` to install Rust and install the Solana CLI.
  4. Run `cargo new sniper_bot`. Add `tokio`, `solana-client`, `dashmap`, `anyhow`, and `bytemuck` (for zero-copy casting) to your `Cargo.toml`.
- **Objective:** Secure a stable, low-latency New York Rust environment that only bills you for 7 hours a day, achieving a "zero footprint" during off-hours.
- **Infrastructure Security:**
  - **Ephemeral Architecture:** The Bot server is entirely deleted during the day, meaning there is simply "no server = no IP to attack" during off-hours.
  - **DDoS Protection:** When the server is born via the Vultr API, it explicitly enables native Vultr DDoS protection (`"ddos_protection": true`).
  - **Attack Surface Reduction:** The server deployment explicitly disables IPv6 (`"enable_ipv6": false`) to minimize the attack surface.
  - **Anti-Forensics:** Backups are disabled (`"backups": "disabled"`) so that the server leaves "no persistent traces" after it is killed.

### The Zero-Copy WSS Ingestor
- **What to Do:** 1. Prompt your AI: "Write a Rust script using PubsubClient to connect to Helius WSS."
  2. Define a `#[repr(C)]` struct representing the exact byte layout of an Orca Whirlpool.
  3. Use `bytemuck` to cast the incoming raw WSS bytes directly into the struct without using standard deserialization.
  4. Write a dynamic scanner that pulls the Orca Whirlpool factory state and targets 3 to 5 'Long-Tail' pools (TVL between $50,000 and $250,000). We are hunting high-volatility, low-competition meme coins or newly bridged tokens where latency is less critical than structural arbitrage.
- **Objective:** Verify the server parses real-time blockchain state changes in nanoseconds, safely bypassing the standard WebSocket deserialization lag.

### RAM Matrix & Priority Request Manager
- **What to Do:** 1. Create a `DashMap<Pubkey, PoolState>` to act as the global brain.
  2. Implement `request_manager.rs` to hold a "Strike Reserve" of 2-3 API calls to protect your Helius free tier.
  3. Start a secondary thread that continuously overwrites the RAM matrix with the zero-copy WSS data.
- **Objective:** Prove the server maintains a live mirror of the market while guaranteeing Helius rate limits never block an execution strike.

---

## Phase 2: The Shield & Sword
**Mission:** Forge the Anchor smart contract that executes the flash swap and guarantees the zero-risk atomic revert.

### Smart Contract Scaffolding
- **What to Do:** 1. Run `anchor init zero_risk_arb`.
  2. Prompt the AI: "Write the `#[derive(Accounts)]` struct for an Anchor program that interacts with the Orca Whirlpool program. Include strict `#[account(mut)]` constraints."
  3. Verify the structs include your burner wallet, the Whirlpool address, and the Token Vaults.
- **Objective:** Lay down the security checkpoints so malicious actors cannot drain your contract.

### The Sword (Orca Flash Swap & Callback)
- **What to Do:** 1. Prompt the AI: "Write an Anchor instruction to invoke an Orca Whirlpool swap."
  2. Prompt the AI separately: "Write the `whirlpool_swap_callback` function. Inside this callback, route the borrowed tokens to a secondary swap, then repay the Whirlpool."
  3. Manually review the CPI (Cross-Program Invocation) context to ensure the callback signature perfectly matches Orca's requirements.
- **Objective:** Successfully borrow institutional liquidity, use it, and return it within a single atomic transaction block.

### The Shield (Atomic Revert) & Rent Scavenger
- **What to Do:** 1. At the very top of your main instruction, record the `starting_balance` of your specific token account.
  2. At the very bottom of the instruction, record the `ending_balance`.
  3. At the very end of your Anchor instruction (after the balance check), if the swap was successful, add a `close_account` CPI call for any temporary token accounts created during the arb.
  4. Code the mathematical trap: `if ending_balance < starting_balance { return err!(CustomError::LossDetected); }`.
- **The Trap:** Ensure the `require!` check happens after the accounts are closed or include the reclaimed rent in the `ending_balance` calculation.
- **Objective:** Guarantee that if the flash swap fails to yield a net positive, the entire transaction crashes and reverts. Guarantee that every successful strike returns the 0.002 SOL rent to your wallet immediately, maintaining a "Zero-Waste" capital flow.

### Devnet Deployment
- **What to Do:** 1. Run `solana config set --url devnet`.
  2. Run `solana airdrop 2` to get free test gas.
  3. Run `anchor build` and `anchor deploy`.
  4. Copy the newly generated Program ID and paste it into your Rust bot's `lib.rs`.
- **Objective:** Put the compiled smart contract onto the live test network to ensure the Rust bot can route to it.

---

## Phase 3: Shadow Mode Testing
**Mission:** Build zero-RPC bundles locally and simulate Mainnet execution through the "Jito Void" to protect your capital.

### The Local Forge (Zero-RPC Bundles)
- **What to Do:** 1. In your Rust bot, write the logic that takes a "Hot" signal from your RAM Scorer.
  2. Program the bot to derive all required PDAs (Tick Arrays, Oracles) locally in Rust instead of pinging Helius.
  3. Construct the `VersionedTransaction` targeting your Anchor Program ID.
- **Objective:** Build the entire execution payload locally in microseconds without making a single slow RPC call.

### Shadow Strike Simulation
- **What to Do:** 1. Muzzle the bot by commenting out the Jito execution line (`// jito.send_bundle(&transaction).await;`).
  2. Code the bot to print: `[SHADOW STRIKE] Target: $X Profit | Tip: Y% | Latency: Z ms`.
  3. Run the bot against the live Mainnet WSS feed.
- **Objective:** Prove the bot's logic and zero-copy byte extraction perfectly align with real market conditions without risking a single lamport.

### The Jito Void (Revert Verification) & The Statistical Crucible (Alpha Verification)
- **What to Do:** 1. Un-comment the Jito endpoint, but set the Jito tip to an intentionally low, guaranteed-to-fail amount (e.g., 1 lamport).
  2. Fire 10 transactions directly to the New York Block Engine.
  3. Verify that your 0.0156 SOL balance remains untouched.
  4. Implement a hard-coded statistical threshold in `manifest.rs`. The bot must simulate exactly 100 Shadow Strikes.
- **The Crucible Gate:** Calculate the Win Rate (Strikes where Retained Profit > 0) and the Expectancy (Average Win Amount * Win Rate - Average Loss Amount * Loss Rate).
- **Objective:** Confirm the "Jito Void" architecture works. Reverted transactions must never hit validators and must cost absolutely zero network gas. If the Win Rate is less than 75% or the Expectancy is negative, the bot is structurally forbidden from transitioning to Phase 4 (Live Fire). It must execute `std::process::exit(1)` and log `[ALPHA VERIFICATION FAILED - HALTING]`.

---

## Phase 4: Live Fire
**Mission:** Migrate to Mainnet, arm the Iron Spider shield, and engage the $20/day baseline strategy.

### Mainnet Migration
- **What to Do:** 1. Switch your Solana CLI to `mainnet-beta`.
  2. Deploy the Anchor program to Mainnet (This will cost roughly 0.002 to 0.005 SOL).
  3. Update your Rust bot to use your Mainnet Helius endpoint and the Mainnet NY Jito Block Engine URL.
- **Objective:** Shift the entire architecture into the live adversarial environment.

### Arming the Iron Spider & Predator Tiers
- **What to Do:** 1. Activate `iron_spider.rs` to hard-kill the bot instantly if your wallet drops below 0.002 SOL or if the server time falls outside the **21:00 to 04:00 PHT** daily operational window.
  2. Implement the `evaluate_arbitrage` logic to dynamically tip Jito based on profit size (Mosquito to WhalePlus).
  3. Whitelist strictly 2-3 low-volume Orca pools.
- **Objective:** Load the fuel, arm the capital protections, and ensure the bot only pays the absolute mathematical minimum bribe required to win the block.

### Engagement & Architecture Directives
- **What to Do:** 1. **Final Build (The musl Target):** Execute `rustup target add x86_64-unknown-linux-musl` and run `cargo build --release --target x86_64-unknown-linux-musl`. Compile for the `x86_64-unknown-linux-musl` target to bundle everything into one single, tiny binary. This eliminates the overhead of dynamic linking.
  2. **Run the Bot:** Run `sudo nice -n -20 ./target/release/sniper_bot` to give the bot maximum CPU priority over all other OS processes.
  3. Take your hands off the keyboard and watch the terminal.

- **The Dual-Server Architecture:**
  - **Server 1 (The Log/Controller Node):** A permanent, low-cost Vultr VPS. It runs `phoenix.rs` 24/7 as a background service. It acts as the "Intel-Node" to parse high-speed news feeds, broadcasting an `ABORT_STRIKE` flag to the main bot if a negative event occurs. It is also the secure vault that pushes logs to GitHub.
  - **Server 2 (The Executor Node):** The ephemeral High-Frequency Cloud Compute instance created daily at **21:00 PHT (13:00 UTC)** and destroyed at **04:00 PHT (20:00 UTC)**.

- **State Persistence (The GitHub Vault):** - At **03:58 AM PHT (19:58 UTC) daily**, `phoenix.rs` (on the Log Node) commands the Executor Node via SSH to `git commit` and `git push` its `manifest.json` and `manifest.log` to a private GitHub repository before the Executor is destroyed.

- **Adaptive Logic with Market Skepticism:**
  - **RAM Memory Rule:** Maintain a 15-minute Sliding Window strictly in RAM on the Executor Node. Discard state data older than 900 seconds from the active array to prevent overfitting to dead market states. Do NOT delete lines from the persistent `manifest.log`.
  - **Overrule Logic:** If volatility > threshold, the bot must IGNORE its adapted RAM memory and revert to the Baseline Predator Tier.

- **Objective:** Achieve autonomous operation. Let the bot passively monitor the RAM matrix until a profitable gap triggers a risk-free Jito Strike. Prevent the bot from being "tricked" by temporary market manipulation.
