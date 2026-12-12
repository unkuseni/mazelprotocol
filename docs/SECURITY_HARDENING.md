# Security hardening — implemented changes

This document describes the first implementation slice of the improvement
plan: the P0 security and correctness fixes, plus the critical client/bot
repairs. It is intentionally scoped. Larger redesigns (verifiable winner
counts, LP/syndicate custody, authority role separation) are listed under
"Remaining work".

## 1. On-chain: main lottery

### 1.1 Randomness provenance (P0)

`commit_randomness` and `execute_draw` now require:

- `randomness_account.owner` is the Switchboard On-Demand program
  (mainnet or devnet), and
- `RandomnessAccountData.queue == LotteryState.switchboard_queue`.

Previously the programs only parsed the account data. A malicious authority
could pass an account owned by its own program, with attacker-chosen bytes,
and choose the winning numbers. See
`programs/mazelprotocol/src/instructions/commit_randomness.rs` and
`.../execute_draw.rs`, plus `is_switchboard_on_demand_program` and
`validate_economic_params` in `constants.rs`.

### 1.2 No cancel after reveal (P0)

`cancel_draw` now takes the committed randomness account and rejects the
cancel when `RandomnessAccountData.reveal_slot != 0`. Once the oracle has
revealed the value the authority can no longer cancel and retry an
unfavourable draw. The account must match
`LotteryState.current_randomness_account`.

### 1.3 Reveal-slot handling (liveness)

`execute_draw` (and Quick Pick's execute) no longer uses
`get_value(current_slot)`, which only succeeds in the exact reveal slot.
It now checks `reveal_slot != 0`, `current_slot >= reveal_slot`, and a
10-slot post-reveal window, then reads the value directly. This makes the
draw survive a transaction that lands one or more slots after the oracle
reveal.

### 1.4 Per-draw payout cap (P0 partial)

`DrawResult` gains `total_paid: u64`. Every USDC claim (single, bulk, and
claim-all) is capped by:

```
total_paid + total_reclaimed <= total_committed
```

and increments `total_paid` after the transfer. This stops an
under-reported winner count from draining funds booked for another draw or
the re-seeded jackpot. `reclaim_expired_prizes` now accounts for
`total_paid` as well.

This is a stopgap: it caps the aggregate payout but does not make the
per-winner distribution fair. The durable fix is claim registration +
on-chain settlement (or Merkle proofs), described in the improvement plan.

### 1.5 Economic parameter bounds (P0)

`initialize` and both phases of the config timelock now enforce:

- ticket price in [\$0.10, \$100],
- seed in [\$50,000, \$2,000,000],
- `hard_cap <= \$10,000,000` and `hard_cap <= 10 * seed_amount`,
- `seed < soft < hard`.

### 1.6 Emergency transfer cap (P0)

The per-call and 24-hour emergency-transfer caps for `FundSource::PrizePool`
are now based on the **current prize-pool token balance**, not on the
configurable `hard_cap`. This removes the "raise hard_cap, drain the pool"
path.

### 1.7 Stuck-draw recovery preserves tickets (P0)

`advance_draw`'s timeout branch previously reset the ticket counter and
incremented the draw id, permanently orphaning every ticket in a
committed-but-unexecuted draw (no `DrawResult` exists for the skipped id and
there is no refund instruction). It now resets the draw **in place**, keeps
`current_draw_id` and `current_draw_tickets`, and makes the draw immediately
eligible for a retry.

### 1.8 Role separation (P0)

`LotteryState` now has three optional roles appended at the end of the
account (so existing field offsets are unchanged):

| Role | Can do | Cannot do |
|---|---|---|
| `keeper` | `commit_randomness`, `execute_draw` | withdraw funds, configure, unpause |
| `treasury` | `withdraw_house_fees` (to its own/authority ATA) | draw, configure, unpause |
| `guardian` | `pause` | unpause, move funds, configure |

All roles default to the authority at initialization, preserving existing
behaviour. `set_roles` (authority-only) updates them. `accept_authority`
migrates any role that still points at the old authority, so role separation
survives an authority rotation. `deploy.ts` accepts optional
`KEEPER_PUBKEY`, `TREASURY_PUBKEY`, and `GUARDIAN_PUBKEY` environment
variables and calls `set_roles` when any are set.

This does not make the authority trustless: `set_roles`, unpause, emergency
transfers, and config changes are still authority-only. The authority should
be a multisig; the draw bot should run with the keeper key, not the authority
key.

## 2. On-chain: Quick Pick

The same Switchboard owner/queue checks and reveal-slot handling were added
to Quick Pick's commit and execute instructions.

### 2.1 Cross-program authority fixed

Quick Pick no longer wraps the main program's `LotteryState` in a
Quick Pick-owned `#[account]` type. Anchor's owner check would reject the
real main-owned account at runtime. Instead:

- `QuickPickState` now stores `authority` and `switchboard_queue`,
  snapshotted at initialization (state size +64 bytes).
- `initialize` requires the passed main program account to equal the
  hardcoded `MAIN_LOTTERY_PROGRAM_ID`; otherwise an attacker could front-run
  initialization with a look-alike program and install themselves as QP
  authority.
- `initialize` takes `mainLotteryProgram` and `mainLotteryState` as raw
  `AccountInfo`s, verifies the program is executable, the state is owned by
  that program, the state key is the canonical `["lottery"]` PDA, and the
  signer is the authority in the deserialized state.
- Every privileged instruction uses `has_one = authority` against
  `QuickPickState`; the main state account was removed from those account
  lists.
- The bot and QP tests were updated to the new account lists.

Remaining QP risk: this has not been exercised on a validator. The next step
is an `anchor test` (or LiteSVM) case that initializes QP against a real
main-lottery state and verifies that a non-authority caller fails.

## 3. Client and bots

- **First purchase fixed:** `initUserStats` now passes the `user` account
  name required by the IDL, not `player`.
- **LP page fixed:** LP actions create/fetch the user's USDC ATA instead of
  passing the wallet pubkey as a token account.
- **SPA fallback:** added `app/public/_redirects` so deep links on
  Cloudflare Pages do not 404.
- **Remote D1 scripts:** added `db:migrate:remote`, `db:seed:remote`, and
  `db:setup:remote`.
- **Customer bot layout fixed:** `pending_authority` is deserialized as
  `Option<Pubkey>` (1 byte when `None`) instead of a fixed 33-byte array;
  the `DrawResult` mirror now includes the new fields.
- **Draw bot cadence:** the bot waits until `next_draw_timestamp` instead
  of committing at the start of the one-hour window. This stops the draw
  time drifting ~58 minutes earlier each day and stops Quick Pick from
  retrying five minutes early.
- **Reveal polling:** the bot polls the Switchboard randomness account for
  up to 10 seconds before submitting `execute_draw`.

## 4. Verification performed

Because Anchor CLI and a working pinned Rust 1.89 toolchain were unavailable
in this environment, verification used the installed stable toolchain:

```bash
cargo +stable check --lib -p mazelprotocol -p quickpick
cargo +stable check -p mazelprotocol-draw-bot -p mazelprotocol-customer-bot
cargo +stable test --lib -p mazelprotocol -p quickpick          # 87 + 48 passed
cargo +stable test -p mazelprotocol --test integration_tests   # 62 passed
cargo +stable test -p mazelprotocol-draw-bot -p mazelprotocol-customer-bot # 16 + 6 passed
cargo +stable fmt --all -- --check
```

The bot build required a locally extracted OpenSSL development package
because the environment has no `pkg-config`/`libssl-dev`; this is an
environment limitation, not a repository change. Anchor integration tests
(`anchor test`), the IDL regeneration, and `migrations/verify.ts` were not
run. The Quick Pick authority refactor compiles and its unit tests pass, but
its initialize path still needs a validator test against a real main-lottery
state. Full-repo `biome check src/` still reports pre-existing errors
unrelated to these changes.

## 5. Deployment notes

- `DrawResult` grew by 8 bytes (166 → 174, including the 8-byte Anchor
  discriminator). Deploy a fresh program or migrate existing draw accounts;
  do not reuse an old account layout.
- `LotteryState` grew by 96 bytes (keeper/treasury/guardian appended at the
  end, preserving existing offsets). Deploy fresh or migrate existing state.
- To separate keys, set the optional `KEEPER_PUBKEY`, `TREASURY_PUBKEY`,
  and `GUARDIAN_PUBKEY` env vars when running `migrations/deploy.ts`, or
  call `set_roles` directly. Run the draw bot with the keeper key.
- `cancel_draw` now requires the randomness account in its account list.
  Update any operator scripts.
- `QuickPickState` grew by 64 bytes (authority + switchboard queue). Deploy
  fresh or migrate existing Quick Pick state accounts.
- Quick Pick `initialize` now takes `mainLotteryProgram` and
  `mainLotteryState`. All other QP instructions no longer take the main
  state account. Update QP clients, scripts, and tests.
- If the main program ID changes, update both `Anchor.toml`/`declare_id!`
  **and** `MAIN_LOTTERY_PROGRAM_ID` in `programs/quickpick/src/constants.rs`.
- The checked-in app IDL is stale and was not regenerated. Regenerate it with
  `anchor build` / `anchor idl build` before deploying the frontend.
- Program IDs in `Anchor.toml` are still placeholders. Run `anchor keys sync`
  and update app/bot configuration before any deployment.

## 6. Remaining work (priority order)

1. Run a validator test for the Quick Pick authority refactor: initialize
   QP against a real main state, verify a non-authority caller fails, and
   verify the owner/PDA checks.
2. Claim registration + settlement (or Merkle proofs) to remove the
   trusted winner-count input entirely.
3. Operationalize the new roles: run the authority as a multisig, set the
   keeper to the draw bot, set treasury/guardian to separate keys, and move
   the program upgrade authority to a multisig.
4. LP principal protection and syndicate escrow/snapshot redesign.
5. Regenerate the IDL and run the full `anchor test` suite in CI.
6. Add adversarial tests: fake Switchboard account, cancel-after-reveal,
   under/over-reported counts, claim cap, emergency cap, config bounds.
