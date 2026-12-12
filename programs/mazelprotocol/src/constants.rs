//! MazelProtocol - Constants
//!
//! This module contains all the configuration constants for the lottery protocol,
//! including game parameters, fee tiers, prize structures, and system limits.

use anchor_lang::prelude::Pubkey;
use switchboard_on_demand::program_id::{ON_DEMAND_DEVNET_PID, ON_DEMAND_MAINNET_PID};

// ============================================================================
// PROGRAM SEEDS
// ============================================================================

/// PDA seed for the lottery state account
pub const LOTTERY_SEED: &[u8] = b"lottery";
/// PDA seed for individual tickets
pub const TICKET_SEED: &[u8] = b"ticket";
/// PDA seed for draw results
pub const DRAW_SEED: &[u8] = b"draw";
/// PDA seed for user statistics
pub const USER_SEED: &[u8] = b"user";
/// PDA seed for staking accounts (future feature)
pub const STAKE_SEED: &[u8] = b"stake";
/// PDA seed for syndicates
pub const SYNDICATE_SEED: &[u8] = b"syndicate";

/// PDA seed for quick pick express
pub const QUICK_PICK_SEED: &[u8] = b"quick_pick";
/// PDA seed for syndicate wars
pub const SYNDICATE_WARS_SEED: &[u8] = b"syndicate_wars";
/// PDA seed for unified ticket accounts (bulk purchases)
pub const UNIFIED_TICKET_SEED: &[u8] = b"unified_ticket";
/// PDA seed for challenge records (bonded draw disputes)
pub const CHALLENGE_SEED: &[u8] = b"challenge";
/// PDA seed for prize pool USDC token account
pub const PRIZE_POOL_USDC_SEED: &[u8] = b"prize_pool_usdc";
/// PDA seed for house fee USDC token account
pub const HOUSE_FEE_USDC_SEED: &[u8] = b"house_fee_usdc";
/// PDA seed for insurance pool USDC token account
pub const INSURANCE_POOL_USDC_SEED: &[u8] = b"insurance_pool_usdc";

/// PDA seed for LP pool state account
pub const LP_POOL_SEED: &[u8] = b"lp_pool";
/// PDA seed for LP pool USDC token account
pub const LP_POOL_USDC_SEED: &[u8] = b"lp_pool_usdc";
/// PDA seed for per-user LP position accounts
pub const LP_POSITION_SEED: &[u8] = b"lp_position";

// ============================================================================
// GAME PARAMETERS (Main 6/46 Lottery)
// ============================================================================

/// Ticket price in USDC lamports ($2.50 = 2,500,000 lamports with 6 decimals)
pub const TICKET_PRICE: u64 = 2_500_000;

/// Number of numbers to pick per ticket
pub const NUMBERS_PER_TICKET: usize = 6;

/// Minimum valid lottery number
pub const MIN_NUMBER: u8 = 1;

/// Maximum valid lottery number (6/46 matrix)
pub const MAX_NUMBER: u8 = 46;

/// Draw interval in seconds (24 hours)
pub const DRAW_INTERVAL: i64 = 86400;

/// Time before draw when ticket sales close (1 hour before draw)
pub const TICKET_SALE_CUTOFF: i64 = 3600;

/// Timeout for draw commit (1 hour) - if reveal doesn't happen, draw can be cancelled
pub const DRAW_COMMIT_TIMEOUT: i64 = 3600;

/// Time in seconds after the scheduled draw time before permissionless
/// draw advancement is allowed. Gives the bot a fair chance to execute
/// before fallback kicks in.
pub const DRAW_ADVANCEMENT_TIMEOUT: i64 = 1800; // 30 minutes

/// Minimum delay in seconds between execute_draw and finalize_draw.
/// Gives independent indexers time to compute winner counts and submit
/// them before a malicious operator can fabricate counts. Combined with
/// permissionless finalization, this prevents unilateral winner-count control.
pub const FINALIZATION_DELAY: i64 = 120; // 2 minutes

/// Ticket claim expiration period (90 days in seconds)
/// After this period from draw execution, tickets can no longer be claimed
/// Set to 0 to disable expiration (tickets can be claimed forever)
pub const TICKET_CLAIM_EXPIRATION: i64 = 90 * 24 * 60 * 60; // 90 days

/// Safety buffer after claim expiration before prizes can be reclaimed.
/// This prevents a race condition where a legitimate claim transaction
/// submitted just before the deadline could fail because the authority
/// reclaimed the funds first. The buffer gives pending claims time to
/// finalize before funds are swept back to reserve.
pub const RECLAIM_BUFFER: i64 = 24 * 60 * 60; // 24 hours

// ============================================================================
// DYNAMIC FEE TIERS
// ============================================================================

/// Fee tier 1 threshold: $500,000
pub const FEE_TIER_1_THRESHOLD: u64 = 500_000_000_000;
/// Fee tier 2 threshold: $1,000,000
pub const FEE_TIER_2_THRESHOLD: u64 = 1_000_000_000_000;
/// Fee tier 3 threshold: $1,500,000
pub const FEE_TIER_3_THRESHOLD: u64 = 1_500_000_000_000;

/// Fee tier 1: 28% (jackpot < $500k)
pub const FEE_TIER_1_BPS: u16 = 2800;
/// Fee tier 2: 32% ($500k - $1M)
pub const FEE_TIER_2_BPS: u16 = 3200;
/// Fee tier 3: 36% ($1M - $1.5M)
pub const FEE_TIER_3_BPS: u16 = 3600;
/// Fee tier 4: 40% (> $1.5M)
pub const FEE_TIER_4_BPS: u16 = 4000;
/// Fee during rolldown: 28%
pub const FEE_ROLLDOWN_BPS: u16 = 2800;

// ============================================================================
// JACKPOT CAPS (Rolldown System)
// ============================================================================

/// Soft cap: $1,750,000 - Probabilistic rolldown begins
pub const SOFT_CAP: u64 = 1_750_000_000_000;
/// Hard cap: $2,250,000 - Forced rolldown
pub const HARD_CAP: u64 = 2_250_000_000_000;
/// Default value for the configurable `jackpot_cap` field on LotteryState.
/// NOTE: This is a DISPLAY/UI cap, NOT the hard rolldown trigger.
/// The actual rolldown mechanics use `soft_cap` (probabilistic trigger) and
/// `hard_cap` (forced trigger). This field exists for backward compatibility
/// and UI display; it defaults to the same value as SOFT_CAP.
pub const JACKPOT_CAP: u64 = 1_750_000_000_000;
/// Initial seed amount: $500,000
pub const SEED_AMOUNT: u64 = 500_000_000_000;

// ============================================================================
// ECONOMIC PARAMETER BOUNDS
// ============================================================================
//
// These bounds are enforced by both `initialize` and the config timelock.
// They prevent a misconfigured or compromised authority from deploying an
// economically broken lottery or from inflating `hard_cap` purely to raise
// the emergency-transfer ceiling.

/// Minimum ticket price: $0.10 (USDC, 6 decimals)
pub const MIN_TICKET_PRICE: u64 = 100_000;
/// Maximum ticket price: $100.00 (USDC, 6 decimals)
pub const MAX_TICKET_PRICE: u64 = 100_000_000;
/// Minimum seed amount: $50,000
pub const MIN_SEED_AMOUNT: u64 = 50_000_000_000;
/// Maximum seed amount: $2,000,000
pub const MAX_SEED_AMOUNT: u64 = 2_000_000_000_000;
/// Absolute maximum hard cap: $10,000,000
pub const MAX_HARD_CAP: u64 = 10_000_000_000_000;
/// The hard cap may not exceed this multiple of the seed amount.
pub const MAX_HARD_CAP_SEED_MULTIPLE: u64 = 10;

/// Validate the main lottery's economic parameters.
///
/// Returns `true` only when the ticket price and seed are inside their allowed
/// ranges, the caps are ordered (`seed < soft < hard`), and the hard cap is
/// bounded both absolutely and relative to the seed.
pub fn validate_economic_params(
    ticket_price: u64,
    seed_amount: u64,
    soft_cap: u64,
    hard_cap: u64,
) -> bool {
    ticket_price >= MIN_TICKET_PRICE
        && ticket_price <= MAX_TICKET_PRICE
        && seed_amount >= MIN_SEED_AMOUNT
        && seed_amount <= MAX_SEED_AMOUNT
        && soft_cap > seed_amount
        && hard_cap > soft_cap
        && hard_cap <= MAX_HARD_CAP
        && hard_cap <= seed_amount.saturating_mul(MAX_HARD_CAP_SEED_MULTIPLE)
}

/// Returns `true` when `program_id` is either the Switchboard On-Demand
/// mainnet or devnet program.
///
/// Randomness accounts must be owned by one of these programs; this is the
/// check that stops a malicious authority from passing a look-alike account
/// with attacker-chosen bytes.
pub fn is_switchboard_on_demand_program(program_id: &Pubkey) -> bool {
    *program_id == ON_DEMAND_MAINNET_PID || *program_id == ON_DEMAND_DEVNET_PID
}

// ============================================================================
// PRIZE ALLOCATION (Basis Points - 10000 = 100%)
// ============================================================================

/// Jackpot allocation: 55.6%
pub const JACKPOT_ALLOCATION_BPS: u16 = 5560;
/// Fixed prize allocation: 39.4%
pub const FIXED_PRIZE_ALLOCATION_BPS: u16 = 3940;
/// Reserve allocation: 3%
pub const RESERVE_ALLOCATION_BPS: u16 = 300;
/// Insurance pool allocation: 2%
pub const INSURANCE_ALLOCATION_BPS: u16 = 200;

// ============================================================================
// LP (LIQUIDITY PROVIDER) PARAMETERS
// ============================================================================

/// Default LP reward share of house fees: 67%
/// When house_fee_bps is 2800 (28%), LPs earn 2800 * 67% = 1876 bps of ticket price
/// That's $2.50 * 18.76% = $0.469 per ticket
pub const DEFAULT_LP_REWARD_BPS: u16 = 6700;

/// Maximum LP reward share: 80% of house fees
pub const MAX_LP_REWARD_BPS: u16 = 8000;

/// Minimum LP deposit: 1 USDC (1,000,000 lamports with 6 decimals)
pub const MIN_LP_DEPOSIT: u64 = 1_000_000;

// ============================================================================
// FIXED PRIZES (Normal Mode)
// ============================================================================

/// Match 5 prize: $4,000
pub const MATCH_5_PRIZE: u64 = 4_000_000_000;
/// Match 4 prize: $150
pub const MATCH_4_PRIZE: u64 = 150_000_000;
/// Match 3 prize: $5
pub const MATCH_3_PRIZE: u64 = 5_000_000;
/// Match 2 value: $2.50 (free ticket)
pub const MATCH_2_VALUE: u64 = 2_500_000;

// ============================================================================
// ROLLDOWN ALLOCATION (Basis Points - Percentage of Jackpot)
// ============================================================================

/// Match 5 rolldown allocation: 25%
pub const ROLLDOWN_MATCH_5_BPS: u16 = 2500;
/// Match 4 rolldown allocation: 35%
pub const ROLLDOWN_MATCH_4_BPS: u16 = 3500;
/// Match 3 rolldown allocation: 40%
pub const ROLLDOWN_MATCH_3_BPS: u16 = 4000;

// ============================================================================
// QUICK PICK EXPRESS PARAMETERS (5/35 Matrix)
// ============================================================================

/// Quick Pick ticket price: $1.50
pub const QUICK_PICK_TICKET_PRICE: u64 = 1_500_000;
/// Quick Pick: Pick 5 numbers
pub const QUICK_PICK_NUMBERS: u8 = 5;
/// Quick Pick: Range 1-35
pub const QUICK_PICK_RANGE: u8 = 35;
/// Quick Pick draw interval: 4 hours (14400 seconds)
pub const QUICK_PICK_INTERVAL: i64 = 14400;

/// Quick Pick seed amount: $5,000
pub const QUICK_PICK_SEED_AMOUNT: u64 = 5_000_000_000;
/// Quick Pick soft cap: $30,000
pub const QUICK_PICK_SOFT_CAP: u64 = 30_000_000_000;
/// Quick Pick hard cap: $50,000
pub const QUICK_PICK_HARD_CAP: u64 = 50_000_000_000;

// Quick Pick Fee Tiers
pub const QUICK_PICK_FEE_TIER_1_THRESHOLD: u64 = 10_000_000_000; // $10,000
pub const QUICK_PICK_FEE_TIER_2_THRESHOLD: u64 = 20_000_000_000; // $20,000
pub const QUICK_PICK_FEE_TIER_3_THRESHOLD: u64 = 30_000_000_000; // $30,000
pub const QUICK_PICK_FEE_TIER_1_BPS: u16 = 3000; // 30%
pub const QUICK_PICK_FEE_TIER_2_BPS: u16 = 3300; // 33%
pub const QUICK_PICK_FEE_TIER_3_BPS: u16 = 3600; // 36%
pub const QUICK_PICK_FEE_TIER_4_BPS: u16 = 3800; // 38%
pub const QUICK_PICK_FEE_ROLLDOWN_BPS: u16 = 2800; // 28%

// Quick Pick Fixed Prizes (Normal Mode)
pub const QUICK_PICK_MATCH_4_PRIZE: u64 = 100_000_000; // $100
pub const QUICK_PICK_MATCH_3_PRIZE: u64 = 4_000_000; // $4

// Quick Pick Rolldown Allocation
pub const QUICK_PICK_ROLLDOWN_MATCH_4_BPS: u16 = 6000; // 60%
pub const QUICK_PICK_ROLLDOWN_MATCH_3_BPS: u16 = 4000; // 40%

// Quick Pick Prize Pool Allocation
pub const QUICK_PICK_JACKPOT_ALLOCATION_BPS: u16 = 6000; // 60%
pub const QUICK_PICK_FIXED_PRIZE_ALLOCATION_BPS: u16 = 3700; // 37%
pub const QUICK_PICK_INSURANCE_ALLOCATION_BPS: u16 = 300; // 3%

// ============================================================================
// ADVANCED FEATURES
// ============================================================================

/// Syndicate Wars prize pool allocation: 1% of monthly sales
pub const SYNDICATE_WARS_POOL_BPS: u16 = 100;
/// Minimum tickets to qualify for Syndicate Wars
pub const SYNDICATE_WARS_MIN_TICKETS: u64 = 1000;

// ============================================================================
// SYSTEM LIMITS
// ============================================================================

/// Maximum tickets per bulk purchase for individual users
pub const MAX_BULK_TICKETS: usize = 50;
/// Maximum tickets per bulk purchase for syndicates
pub const MAX_SYNDICATE_BULK_TICKETS: usize = 150;
/// Maximum members per syndicate
pub const MAX_SYNDICATE_MEMBERS: usize = 100;
/// Maximum syndicate name length (UTF-8 bytes)
pub const MAX_SYNDICATE_NAME_LENGTH: usize = 32;
/// Maximum manager fee for syndicates: 5%
pub const MAX_MANAGER_FEE_BPS: u16 = 500;
/// Maximum tickets per draw per user
pub const MAX_TICKETS_PER_DRAW_PER_USER: u64 = 5000;
/// Maximum free tickets a user can accumulate
pub const MAX_FREE_TICKETS: u64 = 1000;
/// Basis points denominator
pub const BPS_DENOMINATOR: u64 = 10000;
/// Streak bonus per consecutive draw played (0.5% = 50 bps)
pub const STREAK_BONUS_BPS_PER_DRAW: u16 = 50;
/// Maximum streak bonus in basis points (5% = 500 bps)
pub const MAX_STREAK_BONUS_BPS: u16 = 500;

// ============================================================================
// ACCOUNT SIZES
// ============================================================================

/// LotteryState account size
pub const LOTTERY_STATE_SIZE: usize = 8 + // discriminator
    32 + // authority
    33 + // pending_authority (Option<Pubkey>)
    32 + // switchboard_queue
    32 + // current_randomness_account
    8 +  // current_draw_id
    8 +  // jackpot_balance
    8 +  // reserve_balance
    8 +  // insurance_balance
    8 +  // fixed_prize_balance (dedicated tracked fixed prize pool)
    8 +  // ticket_price
    2 +  // house_fee_bps
    8 +  // jackpot_cap
    8 +  // seed_amount
    8 +  // soft_cap
    8 +  // hard_cap
    8 +  // next_draw_timestamp
    8 +  // draw_interval
    8 +  // commit_slot
    8 +  // commit_timestamp
    8 +  // current_draw_tickets
    8 +  // total_tickets_sold
    8 +  // total_prizes_paid (actual USDC transfers at claim time)
    8 +  // total_prizes_committed (committed at finalization time)
    1 +  // is_draw_in_progress
    1 +  // is_rolldown_active
    1 +  // is_awaiting_finalization
    1 +  // is_paused
    1 +  // is_funded
    1 +  // version
    1 +  // bump
    8 +  // config_timelock_end (Issue 5 fix: timelock for config changes)
    32 + // pending_config_hash (Issue 5 fix: hash of pending config)
    8 +  // emergency_transfer_total (rolling window aggregate)
    8 +  // emergency_transfer_window_start (window start timestamp)
    8 +  // max_rolldown_tickets (circuit breaker for extreme volume events)
    8 +  // sale_target_tickets (0 = disabled, triggers advance_draw when reached)
    32 + // keeper (role separation; appended to preserve existing offsets)
    32 + // treasury (role separation)
    32 + // guardian (role separation)
    0; // no padding remaining

/// Minimum timelock delay for config changes: 24 hours (in seconds)
pub const CONFIG_TIMELOCK_DELAY: i64 = 86400;

/// Default maximum tickets during rolldown (0 = unlimited).
/// Set to 0 to preserve backward compatibility. Operators can raise this
/// via governance. A value of 2,000,000 means ticket sales stop during
/// rolldown once 2M tickets have been sold for the current draw.
pub const DEFAULT_MAX_ROLLDOWN_TICKETS: u64 = 0; // 0 = unlimited (backward compatible)

/// Minimum interval between draws in seconds (1 hour).
/// Prevents sale-target-triggered draws from firing too rapidly.
pub const MIN_DRAW_INTERVAL: i64 = 3600;

/// Default sale target tickets (0 = disabled, time-only mode).
/// When > 0, advance_draw can trigger when current_draw_tickets reaches this target
/// AND MIN_DRAW_INTERVAL has elapsed since the start of the current draw cycle.
pub const DEFAULT_SALE_TARGET_TICKETS: u64 = 0;

// ============================================================================
// CHALLENGE SYSTEM (bonded draw disputes)
// ============================================================================

/// Bond a challenger must post to challenge a finalized draw's winner
/// counts. Held in the insurance pool's token account until resolution.
/// $500 USDC — meaningful enough to deter spam, affordable for a legitimate
/// dispute over a multi-million-dollar jackpot.
pub const CHALLENGE_BOND: u64 = 500_000_000;

/// Reward paid to a challenger whose challenge is UPHELD (1x bond, funded
/// from the insurance pool). A correct challenger therefore nets +$500.
pub const CHALLENGE_REWARD: u64 = 500_000_000;

/// Maximum time an unresolved challenge can freeze a draw's claims before
/// anyone may release it (7 days). Neutral release refunds the bond without
/// reward, so claims can never be frozen forever by an absent authority.
pub const CHALLENGE_RESOLUTION_TIMEOUT: i64 = 7 * 24 * 60 * 60;

/// ChallengeRecord account size
pub const CHALLENGE_RECORD_SIZE: usize = 8 + // discriminator
    32 + // challenger
    8 +  // draw_id
    8 +  // bond_amount
    20 + // alternative_winner_counts (5 x u32)
    32 + // evidence_hash
    8 +  // timestamp
    1 +  // resolved
    1 +  // upheld
    1 +  // bump
    7; // padding

/// DrawResult account size
pub const DRAW_RESULT_SIZE: usize = 8 + // discriminator
    8 +  // draw_id
    6 +  // winning_numbers
    32 + // randomness_proof (32 bytes for signature)
    8 +  // timestamp
    8 +  // total_tickets
    1 +  // was_rolldown
    4 +  // match_6_winners
    4 +  // match_5_winners
    4 +  // match_4_winners
    4 +  // match_3_winners
    4 +  // match_2_winners
    8 +  // match_6_prize_per_winner
    8 +  // match_5_prize_per_winner
    8 +  // match_4_prize_per_winner
    8 +  // match_3_prize_per_winner
    8 +  // match_2_prize_per_winner
    1 +  // is_explicitly_finalized
    8 +  // total_committed (Fix #3: per-draw reclaim accounting)
    8 +  // total_reclaimed (Fix #3: per-draw reclaim accounting)
    8 +  // total_paid (per-draw paid liability)
    8 +  // streak_bonus_pool (L-7: pre-funded streak bonus liability)
    8 +  // total_streak_bonus_paid (L-7: streak bonus actually paid out)
    1 +  // challenged (bonded dispute freeze on this draw's claims)
    1 +  // bump
    0; // no padding remaining

/// Ticket account size
pub const TICKET_SIZE: usize = 8 + // discriminator
    32 + // owner
    8 +  // draw_id
    6 +  // numbers
    8 +  // purchase_timestamp
    1 +  // is_claimed
    1 +  // match_count
    8 +  // prize_amount
    33 + // syndicate (Option<Pubkey>)
    1 +  // bump
    8; // padding

/// UserStats account size
pub const USER_STATS_SIZE: usize = 8 + // discriminator
    32 + // wallet
    8 +  // total_tickets
    8 +  // total_spent
    8 +  // total_won
    4 +  // current_streak
    4 +  // best_streak
    4 +  // jackpot_wins
    8 +  // last_draw_participated
    8 +  // tickets_this_draw
    4 +  // free_tickets_available
    1 +  // bump
    16; // padding

/// Syndicate base account size (without members)
pub const SYNDICATE_BASE_SIZE: usize = 8 + // discriminator
    32 + // creator
    32 + // original_creator (immutable, used for PDA seed derivation)
    8 +  // syndicate_id
    32 + // name
    1 +  // is_public
    4 +  // member_count
    8 +  // total_contribution
    2 +  // manager_fee_bps
    32 + // usdc_account
    4 +  // members vec length
    1 +  // bump
    8 +  // pending_tickets (SECURITY: prevents free ticket minting)
    8 +  // pending_tickets_draw
    0; // padding (was 16 — now used by pending_tickets fields)

/// Size per syndicate member
pub const SYNDICATE_MEMBER_SIZE: usize = 32 + // wallet
    8 +  // contribution
    2 +  // share_percentage_bps
    8; // unclaimed_prize (snapshot-based distribution to prevent race condition)

/// Maximum aggregate emergency transfer amount per 24-hour rolling window.
/// Set to 20% of the current prize-pool balance. This prevents a compromised
/// authority from draining the prize pool through repeated small transfers.
pub const EMERGENCY_TRANSFER_DAILY_CAP_BPS: u64 = 2000; // 20% of current pool per 24h

/// Duration of the emergency transfer rolling window in seconds (24 hours).
pub const EMERGENCY_TRANSFER_WINDOW_DURATION: i64 = 86400;

/// Quick Pick state account size
///
/// ## ⚠️ IMPORTANT — READ BEFORE EDITING
/// This constant is for documentation only. The canonical size is
/// `QuickPickState::LEN` defined in `quickpick/src/state.rs`.
/// If you add/remove fields from `QuickPickState`, update the struct AND
/// the `QuickPickState::LEN` impl in quickpick — this doc constant must
/// be kept in sync manually or removed in favor of using `::LEN` directly.
pub const QUICK_PICK_STATE_SIZE: usize = 8 + // discriminator
    8 +  // current_draw
    8 +  // ticket_price
    1 +  // pick_count
    1 +  // number_range
    2 +  // house_fee_bps
    8 +  // draw_interval
    8 +  // next_draw_timestamp
    8 +  // jackpot_balance
    8 +  // soft_cap
    8 +  // hard_cap
    8 +  // seed_amount
    8 +  // match_4_prize
    8 +  // match_3_prize
    8 +  // current_draw_tickets
    8 +  // prize_pool_balance
    8 +  // insurance_balance
    8 +  // reserve_balance
    8 +  // total_tickets_sold
    8 +  // total_prizes_paid
    32 + // current_randomness_account
    8 +  // commit_slot
    8 +  // commit_timestamp
    1 +  // is_draw_in_progress
    1 +  // is_awaiting_finalization
    1 +  // is_rolldown_pending
    1 +  // is_paused
    1 +  // is_funded
    32 + // authority (QP snapshots the main authority at initialization)
    32 + // switchboard_queue (QP snapshots the main queue at initialization)
    1 +  // bump
    8 +  // config_timelock_end (H-2 fix)
    32 + // pending_config_hash (H-2 fix)
    8 +  // emergency_transfer_total (QP-3 fix)
    8 +  // emergency_transfer_window_start (QP-3 fix)
    8; // total_prizes_committed (formerly padding)

/// Quick Pick ticket size
pub const QUICK_PICK_TICKET_SIZE: usize = 8 + // discriminator
    32 + // owner
    8 +  // draw_id
    5 +  // numbers (5 numbers for 5/35)
    8 +  // purchase_timestamp
    1 +  // is_claimed
    1 +  // match_count
    8 +  // prize_amount
    1 +  // bump
    8; // padding

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Calculate dynamic house fee based on jackpot level
pub fn calculate_house_fee_bps(jackpot_balance: u64, is_rolldown: bool) -> u16 {
    if is_rolldown {
        return FEE_ROLLDOWN_BPS;
    }

    if jackpot_balance < FEE_TIER_1_THRESHOLD {
        FEE_TIER_1_BPS
    } else if jackpot_balance < FEE_TIER_2_THRESHOLD {
        FEE_TIER_2_BPS
    } else if jackpot_balance < FEE_TIER_3_THRESHOLD {
        FEE_TIER_3_BPS
    } else {
        FEE_TIER_4_BPS
    }
}

/// Calculate Quick Pick dynamic house fee based on jackpot level
pub fn calculate_quick_pick_house_fee_bps(jackpot_balance: u64, is_rolldown: bool) -> u16 {
    if is_rolldown {
        return QUICK_PICK_FEE_ROLLDOWN_BPS;
    }

    if jackpot_balance < QUICK_PICK_FEE_TIER_1_THRESHOLD {
        QUICK_PICK_FEE_TIER_1_BPS
    } else if jackpot_balance < QUICK_PICK_FEE_TIER_2_THRESHOLD {
        QUICK_PICK_FEE_TIER_2_BPS
    } else if jackpot_balance < QUICK_PICK_FEE_TIER_3_THRESHOLD {
        QUICK_PICK_FEE_TIER_3_BPS
    } else {
        QUICK_PICK_FEE_TIER_4_BPS
    }
}

/// Calculate rolldown probability (basis points) based on jackpot level
/// Returns value between 0 and 10000 (0% to 100%)
///
/// Takes the caps EXPLICITLY: the state's configured `soft_cap`/`hard_cap`
/// values (governed via the config timelock) are authoritative, NOT the
/// module-level constants. Previously the function used the constants
/// internally, so any operator-configured caps were ignored and the
/// probabilistic trigger silently never fired between custom caps.
///
/// # Edge Cases Handled:
/// - soft_cap == hard_cap: Returns 100% probability
/// - range == 0: Returns 100% probability
/// - jackpot_balance between soft_cap and hard_cap: Linear interpolation
/// - Overflow protection with u128 arithmetic
pub fn calculate_rolldown_probability_bps(
    jackpot_balance: u64,
    soft_cap: u64,
    hard_cap: u64,
) -> u16 {
    // Safety check: validate caps configuration
    if soft_cap > hard_cap {
        // Invalid configuration: soft cap exceeds hard cap
        return 0;
    }

    if jackpot_balance < soft_cap {
        return 0;
    }

    if jackpot_balance >= hard_cap || soft_cap == hard_cap {
        return BPS_DENOMINATOR as u16; // 100%
    }

    // Linear interpolation between soft cap and hard cap
    let excess = jackpot_balance.saturating_sub(soft_cap);
    let range = hard_cap.saturating_sub(soft_cap);

    if range == 0 {
        // No range between caps, use 100% probability
        return BPS_DENOMINATOR as u16;
    }

    // Use u128 arithmetic to prevent overflow with detailed calculation
    let numerator = excess as u128 * BPS_DENOMINATOR as u128;
    let denominator = range as u128;

    // Safety check: denominator should never be 0 here due to earlier checks
    if denominator == 0 {
        // Denominator should never be zero due to earlier checks
        return BPS_DENOMINATOR as u16;
    }

    let probability = (numerator / denominator) as u16;

    // Clamp to valid range [0, 10000]
    probability.min(BPS_DENOMINATOR as u16)
}

/// Validate lottery numbers (6/46 matrix)
pub fn validate_lottery_numbers(numbers: &[u8; 6]) -> bool {
    // Check range for each number
    for &num in numbers.iter() {
        if num < MIN_NUMBER || num > MAX_NUMBER {
            return false;
        }
    }

    // Check uniqueness by sorting and comparing adjacent elements
    let mut sorted = *numbers;
    sorted.sort();

    // Verify all numbers are unique and sorted
    for i in 0..5 {
        if sorted[i] >= sorted[i + 1] {
            return false; // Duplicate or not properly sorted
        }
    }

    true
}

/// Validate Quick Pick numbers (5/35 matrix)
pub fn validate_quick_pick_numbers(numbers: &[u8; 5]) -> bool {
    // Check range for each number
    for &num in numbers.iter() {
        if num < MIN_NUMBER || num > QUICK_PICK_RANGE {
            return false;
        }
    }

    // Check uniqueness by sorting and comparing adjacent elements
    let mut sorted = *numbers;
    sorted.sort();

    // Verify all numbers are unique and sorted
    for i in 0..4 {
        if sorted[i] >= sorted[i + 1] {
            return false; // Duplicate or not properly sorted
        }
    }

    true
}

/// Calculate match count between ticket numbers and winning numbers
///
/// # Assumptions:
/// - Both arrays are sorted in ascending order
/// - Both arrays contain unique numbers
/// - Arrays are of valid length (6 for lottery, 5 for quick pick)
///
/// # Returns:
/// - Number of matching numbers (0-6 for lottery, 0-5 for quick pick)
pub fn calculate_match_count(ticket_numbers: &[u8], winning_numbers: &[u8]) -> u8 {
    // Safety check: ensure arrays are not empty
    if ticket_numbers.is_empty() || winning_numbers.is_empty() {
        return 0;
    }

    // Use two-pointer technique for O(n) complexity since arrays are sorted
    let mut matches = 0u8;
    let mut i = 0usize;
    let mut j = 0usize;

    while i < ticket_numbers.len() && j < winning_numbers.len() {
        match ticket_numbers[i].cmp(&winning_numbers[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                matches += 1;
                i += 1;
                j += 1;
            }
        }
    }

    matches
}

/// Calculate fixed prize amount based on match count (Normal Mode)
pub fn calculate_fixed_prize(match_count: u8) -> u64 {
    match match_count {
        5 => MATCH_5_PRIZE,
        4 => MATCH_4_PRIZE,
        3 => MATCH_3_PRIZE,
        2 => MATCH_2_VALUE, // Free ticket
        _ => 0,
    }
}

/// Calculate Quick Pick fixed prize based on match count
pub fn calculate_quick_pick_fixed_prize(match_count: u8) -> u64 {
    match match_count {
        4 => QUICK_PICK_MATCH_4_PRIZE,
        3 => QUICK_PICK_MATCH_3_PRIZE,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_lottery_numbers_valid() {
        let valid_numbers = [1, 10, 20, 30, 40, 46];
        assert!(validate_lottery_numbers(&valid_numbers));
    }

    #[test]
    fn test_validate_lottery_numbers_out_of_range() {
        let invalid_numbers = [0, 10, 20, 30, 40, 46]; // 0 is invalid
        assert!(!validate_lottery_numbers(&invalid_numbers));

        let invalid_numbers = [1, 10, 20, 30, 40, 47]; // 47 is invalid
        assert!(!validate_lottery_numbers(&invalid_numbers));
    }

    #[test]
    fn test_validate_lottery_numbers_duplicates() {
        let duplicate_numbers = [1, 10, 10, 30, 40, 46];
        assert!(!validate_lottery_numbers(&duplicate_numbers));
    }

    #[test]
    fn test_calculate_match_count() {
        let ticket = [1, 2, 3, 4, 5, 6];
        let winning = [1, 2, 3, 7, 8, 9];
        assert_eq!(calculate_match_count(&ticket, &winning), 3);

        let winning_all = [1, 2, 3, 4, 5, 6];
        assert_eq!(calculate_match_count(&ticket, &winning_all), 6);

        let winning_none = [7, 8, 9, 10, 11, 12];
        assert_eq!(calculate_match_count(&ticket, &winning_none), 0);
    }

    #[test]
    fn test_calculate_house_fee_bps() {
        assert_eq!(calculate_house_fee_bps(0, false), FEE_TIER_1_BPS);
        assert_eq!(calculate_house_fee_bps(500_000_000_000, false), FEE_TIER_2_BPS);
        assert_eq!(calculate_house_fee_bps(1_000_000_000_000, false), FEE_TIER_3_BPS);
        assert_eq!(calculate_house_fee_bps(2_000_000_000_000, false), FEE_TIER_4_BPS);
        assert_eq!(calculate_house_fee_bps(2_000_000_000_000, true), FEE_ROLLDOWN_BPS);
    }

    #[test]
    fn test_calculate_rolldown_probability_bps() {
        assert_eq!(calculate_rolldown_probability_bps(0, SOFT_CAP, HARD_CAP), 0);
        assert_eq!(calculate_rolldown_probability_bps(SOFT_CAP, SOFT_CAP, HARD_CAP), 0);
        assert_eq!(calculate_rolldown_probability_bps(HARD_CAP, SOFT_CAP, HARD_CAP), 10000);

        // At midpoint between soft and hard cap, probability should be 50%
        let midpoint = SOFT_CAP + (HARD_CAP - SOFT_CAP) / 2;
        assert_eq!(calculate_rolldown_probability_bps(midpoint, SOFT_CAP, HARD_CAP), 5000);
    }

    #[test]
    fn test_validate_economic_params_accepts_defaults() {
        assert!(validate_economic_params(TICKET_PRICE, SEED_AMOUNT, SOFT_CAP, HARD_CAP));
    }

    #[test]
    fn test_validate_economic_params_rejects_bad_values() {
        // Ticket price bounds
        assert!(!validate_economic_params(MIN_TICKET_PRICE - 1, SEED_AMOUNT, SOFT_CAP, HARD_CAP));
        assert!(!validate_economic_params(MAX_TICKET_PRICE + 1, SEED_AMOUNT, SOFT_CAP, HARD_CAP));

        // Seed bounds
        assert!(!validate_economic_params(TICKET_PRICE, MIN_SEED_AMOUNT - 1, SOFT_CAP, HARD_CAP));
        assert!(!validate_economic_params(
            TICKET_PRICE,
            MAX_SEED_AMOUNT + 1,
            MAX_SEED_AMOUNT + 2,
            MAX_SEED_AMOUNT + 3
        ));

        // Cap ordering
        assert!(!validate_economic_params(TICKET_PRICE, SEED_AMOUNT, SEED_AMOUNT, HARD_CAP));
        assert!(!validate_economic_params(TICKET_PRICE, SEED_AMOUNT, SOFT_CAP, SOFT_CAP));

        // Hard-cap absolute bound
        assert!(!validate_economic_params(
            TICKET_PRICE,
            SEED_AMOUNT,
            MAX_HARD_CAP + 1,
            MAX_HARD_CAP + 2
        ));
    }

    #[test]
    fn test_switchboard_program_id_allowlist() {
        assert!(is_switchboard_on_demand_program(&ON_DEMAND_MAINNET_PID));
        assert!(is_switchboard_on_demand_program(&ON_DEMAND_DEVNET_PID));
        assert!(!is_switchboard_on_demand_program(&Pubkey::new_from_array([9u8; 32])));
    }

    /// The configured state caps must drive the probability — not the module
    /// constants. This test uses caps that differ from the defaults and
    /// verifies the interpolation follows the given caps.
    #[test]
    fn test_calculate_rolldown_probability_bps_uses_passed_caps() {
        let soft = 100_000_000_000u64; // $100k
        let hard = 200_000_000_000u64; // $200k

        // Below the custom soft cap: 0.
        assert_eq!(calculate_rolldown_probability_bps(soft - 1, soft, hard), 0);
        // At the custom soft cap: 0.
        assert_eq!(calculate_rolldown_probability_bps(soft, soft, hard), 0);
        // Midpoint of the CUSTOM range: 50% — even though the default
        // module soft cap ($1.75M) would yield 0 here.
        let mid = soft + (hard - soft) / 2;
        assert_eq!(calculate_rolldown_probability_bps(mid, soft, hard), 5000);
        // At/above the custom hard cap: 100%.
        assert_eq!(calculate_rolldown_probability_bps(hard, soft, hard), 10000);
        assert_eq!(calculate_rolldown_probability_bps(hard + 1, soft, hard), 10000);

        // Invalid configuration (soft > hard) fails closed.
        assert_eq!(calculate_rolldown_probability_bps(hard, hard, soft), 0);

        // Equal caps: 100% at/above the cap.
        assert_eq!(calculate_rolldown_probability_bps(soft, soft, soft), 10000);
    }
}
