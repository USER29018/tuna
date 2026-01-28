use anchor_lang::prelude::*;

////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////
pub(crate) const TICK_ARRAY_SIZE_USIZE: usize = 88;
pub(crate) const POSITION_BITMAP_USIZE: usize = 32;

////////////////////////////////////////////////////////////////////////////////
// Accounts
////////////////////////////////////////////////////////////////////////////////
#[account]
pub struct FusionPoolsConfig {
    pub version: u16,
    pub fee_authority: Pubkey,
    pub collect_protocol_fees_authority: Pubkey,
    pub token_badge_authority: Pubkey,
    pub default_protocol_fee_rate: u16,
    pub default_order_protocol_fee_rate: u16,
    pub default_clp_reward_rate: u16,
    pub reserved: [u8; 170],
}

impl FusionPoolsConfig {
    pub const LEN: usize = 8 + 2 + 32 + 32 + 32 + 2 + 2 + 2 + 170;
}

#[account]
pub struct FusionPool {
    pub bump: [u8; 1],                // 1
    pub version: u16,                 // 2
    pub token_mint_a: Pubkey,         // 32
    pub token_mint_b: Pubkey,         // 32
    pub token_vault_a: Pubkey,        // 32
    pub token_vault_b: Pubkey,        // 32
    pub tick_spacing: u16,            // 2
    pub tick_spacing_seed: [u8; 2],   // 2
    pub fee_rate: u16,                // 2
    pub protocol_fee_rate: u16,       // 2
    pub clp_reward_rate: u16,         // 2
    pub order_protocol_fee_rate: u16, // 2
    pub liquidity: u128,              // 16
    pub sqrt_price: u128,             // 16
    pub tick_current_index: i32,      // 4
    pub protocol_fee_owed_a: u64,     // 8
    pub protocol_fee_owed_b: u64,     // 8
    pub fee_growth_global_a: u128,    // 16
    pub fee_growth_global_b: u128,    // 16
    pub orders_total_amount_a: u64,   // 8
    pub orders_total_amount_b: u64,   // 8
    pub orders_filled_amount_a: u64,  // 8
    pub orders_filled_amount_b: u64,  // 8
    pub olp_fee_owed_a: u64,          // 8
    pub olp_fee_owed_b: u64,          // 8
    pub ma_sqrt_price: u128,          // 16
    pub last_swap_timestamp: u64,     // 8
    pub reserved: [u8; 116],
}

impl FusionPool {
    pub const LEN: usize = 8 + 299 + 116;
}

#[account(zero_copy(unsafe))]
#[repr(C, packed)]
pub struct TickArray {
    pub start_tick_index: i32,
    pub ticks: [Tick; TICK_ARRAY_SIZE_USIZE],
    pub fusion_pool: Pubkey,
}

impl TickArray {
    pub const LEN: usize = 8 + 36 + (Tick::LEN * TICK_ARRAY_SIZE_USIZE);
}

#[account]
pub struct Position {
    pub version: u16,                  // 2
    pub fusion_pool: Pubkey,           // 32
    pub position_mint: Pubkey,         // 32
    pub liquidity: u128,               // 16
    pub tick_lower_index: i32,         // 4
    pub tick_upper_index: i32,         // 4
    pub fee_growth_checkpoint_a: u128, // 16
    pub fee_owed_a: u64,               // 8
    pub fee_growth_checkpoint_b: u128, // 16
    pub fee_owed_b: u64,               // 8
    pub reserved: [u8; 128],
}

impl Position {
    pub const LEN: usize = 8 + 138 + 128;
}

#[account]
#[derive(Default)]
pub struct PositionBundle {
    pub position_bundle_mint: Pubkey,
    pub position_bitmap: [u8; POSITION_BITMAP_USIZE],
}

impl PositionBundle {
    pub const LEN: usize = 8 + 32 + 32 + 64;
}

#[account]
pub struct LimitOrder {
    pub version: u16,             // 2
    pub fusion_pool: Pubkey,      // 32
    pub limit_order_mint: Pubkey, // 32
    pub tick_index: i32,          // 4
    pub amount: u64,              // 8
    pub a_to_b: bool,             // 1
    pub age: u64,                 // 8
    pub reserved: [u8; 128],
}

impl LimitOrder {
    pub const LEN: usize = 8 + 2 + 32 + 32 + 4 + 8 + 1 + 8 + 128;
}

#[account]
pub struct TokenBadge {
    pub token_mint: Pubkey, // 32
    pub reserved: [u8; 128],
}

impl TokenBadge {
    pub const LEN: usize = 8 + 32 + 128;
}

#[zero_copy(unsafe)]
#[repr(C, packed)]
#[derive(Default, Debug, PartialEq)]
pub struct Tick {
    pub initialized: bool,                       // 1
    pub liquidity_net: i128,                     // 16
    pub liquidity_gross: u128,                   // 16
    pub fee_growth_outside_a: u128,              // 16
    pub fee_growth_outside_b: u128,              // 16
    pub age: u64,                                // 8
    pub open_orders_input: u64,                  // 8
    pub part_filled_orders_input: u64,           // 8
    pub part_filled_orders_remaining_input: u64, // 8
    pub fulfilled_a_to_b_orders_input: u64,      // 8
    pub fulfilled_b_to_a_orders_input: u64,      // 8
}

impl Tick {
    pub const LEN: usize = 113;
}

////////////////////////////////////////////////////////////////////////////////
// Bump
////////////////////////////////////////////////////////////////////////////////
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct FusionPoolBumps {
    pub fusion_pool_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct OpenPositionBumps {
    pub position_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default, Copy)]
pub struct OpenPositionWithMetadataBumps {
    pub position_bump: u8,
    pub metadata_bump: u8,
}

////////////////////////////////////////////////////////////////////////////////
// Remaining Accounts
////////////////////////////////////////////////////////////////////////////////
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum AccountsType {
    TransferHookA,
    TransferHookB,
    TransferHookInput,
    TransferHookIntermediate,
    TransferHookOutput,
    SupplementalTickArrays,
    SupplementalTickArraysOne,
    SupplementalTickArraysTwo,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct RemainingAccountsSlice {
    pub accounts_type: AccountsType,
    pub length: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct RemainingAccountsInfo {
    pub slices: Vec<RemainingAccountsSlice>,
}
