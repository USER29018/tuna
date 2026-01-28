// Turn off warning: unexpected `cfg` condition value: `solana`
#![allow(unexpected_cfgs)]
#![allow(unused)]

use anchor_lang::prelude::*;

declare_id!("fUSioN9YKKSa3CUC2YUc4tPkHJ5Y6XW1yz8y6F7qWz9");

pub mod state;
use crate::state::*;

pub mod context;
use crate::context::*;

////////////////////////////////////////////////////////////////////////////////
// Program
////////////////////////////////////////////////////////////////////////////////
#[program]
pub mod fusionamm {
    use super::*;

    /// Initializes a FusionPoolsConfig account that hosts info & authorities
    /// required to govern a set of FusionPools.
    ///
    /// ### Parameters
    /// - `fee_authority` - Authority authorized to initialize fee-tiers and set customs fees.
    /// - `collect_protocol_fees_authority` - Authority authorized to collect protocol fees.
    /// - `token_badge_authority`
    /// - `default_protocol_fee_rate`
    /// - `default_order_protocol_fee_rate`
    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        fee_authority: Pubkey,
        collect_protocol_fees_authority: Pubkey,
        token_badge_authority: Pubkey,
        default_protocol_fee_rate: u16,
        default_order_protocol_fee_rate: u16,
        default_clp_reward_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Initializes a tick_array account to represent a tick-range in a FusionPool.
    ///
    /// ### Parameters
    /// - `start_tick_index` - The starting tick index for this tick-array.
    ///                        Has to be a multiple of TickArray size & the tick spacing of this pool.
    ///
    /// #### Special Errors
    /// - `InvalidStartTick` - if the provided start tick is out of bounds or is not a multiple of
    ///                        TICK_ARRAY_SIZE * tick spacing.
    pub fn initialize_tick_array(
        ctx: Context<InitializeTickArray>,
        start_tick_index: i32,
    ) -> Result<()> {
        Ok(())
    }

    /// Update the accrued fees for a position.
    ///
    /// #### Special Errors
    /// - `TickNotFound` - Provided tick array account does not contain the tick for this position.
    /// - `LiquidityZero` - Position has zero liquidity and therefore already has the most updated fees values.
    pub fn update_fees(ctx: Context<UpdateFees>) -> Result<()> {
        Ok(())
    }

    /// Open a limit order in a FusionPool. A unique token will be minted to represent the limit order
    /// in the users wallet. The limit order will start off with 0 amount.
    ///
    /// ### Parameters
    /// - `tick_index` - The tick specifying the limit order execution price.
    /// - `a_to_b` - The limit order swap direction.
    /// - `with_token_metadata_extension` - If true, the token metadata extension will be initialized.
    pub fn open_limit_order(
        ctx: Context<OpenLimitOrder>,
        tick_index: i32,
        a_to_b: bool,
        with_token_metadata_extension: bool,
    ) -> Result<()> {
        Ok(())
    }

    /// Add tokens to a limit order in the FusionPool.
    ///
    /// ### Parameters
    /// - `amount` - The total amount of tokens the user is willing to deposit.
    pub fn increase_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, IncreaseLimitOrder<'info>>,
        amount: u64,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Remove tokens from a limit order in the FusionPool.
    ///
    /// ### Parameters
    /// - `amount` - The total amount of tokens the user is willing to withdraw.
    pub fn decrease_limit_order<'info>(
        ctx: Context<'_, '_, '_, 'info, DecreaseLimitOrder<'info>>,
        amount: u64,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Close a limit order in a FusionPool. Burns the limit order token in the owner's wallet.
    /// Mint and TokenAccount are based on Token-2022. And Mint account will be also closed.
    ///
    /// ### Authority
    /// - "limit_order_authority" - The authority that owns the limit order token.
    ///
    /// #### Special Errors
    /// - `CloseLimitOrderNotEmpty` - The provided limit order account is not empty.
    pub fn close_limit_order(ctx: Context<CloseLimitOrder>) -> Result<()> {
        Ok(())
    }

    /// Sets the default protocol fee rate for a FusionPoolConfig
    /// Protocol fee rate is represented as a basis point.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `default_protocol_fee_rate` - Rate that is referenced during the initialization of a FusionPool using this config.
    ///
    /// #### Special Errors
    /// - `ProtocolFeeRateMaxExceeded` - If the provided default_protocol_fee_rate exceeds MAX_PROTOCOL_FEE_RATE.
    pub fn set_default_protocol_fee_rate(
        ctx: Context<SetDefaultProtocolFeeRate>,
        default_protocol_fee_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Sets the default limit order protocol fee rate for a FusionPoolConfig
    /// Protocol fee rate is represented as hundredths of a basis point.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `default_order_protocol_fee_rate` - Rate that is referenced during the initialization of a FusionPool using this config.
    ///
    /// #### Special Errors
    /// - `ProtocolFeeRateMaxExceeded` - If the provided default_protocol_fee_rate exceeds MAX_FEE_RATE.
    pub fn set_default_order_protocol_fee_rate(
        ctx: Context<SetDefaultOrderProtocolFeeRate>,
        default_order_protocol_fee_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Sets the default reward rate for concentrated liquidity providers, generated from limit order swaps.
    /// The rate is represented as basis point. (10000 = 100%)
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `default_clp_reward_rate` - The default reward ratio of concentrated liquidity providers to limit orders' liquidity providers
    ///
    /// #### Special Errors
    /// - `ClpRewardRateMaxExceeded` - If the provided default_clp_reward_rate exceeds MAX_CLP_REWARD_RATE.
    pub fn set_default_clp_reward_rate(
        ctx: Context<SetDefaultClpRewardRate>,
        default_clp_reward_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Sets the fee rate for a FusionPool.
    /// Fee rate is represented as hundredths of a basis point.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `fee_rate` - The rate that the pool will use to calculate fees going onwards.
    ///
    /// #### Special Errors
    /// - `FeeRateMaxExceeded` - If the provided fee_rate exceeds MAX_FEE_RATE.
    pub fn set_fee_rate(ctx: Context<SetFeeRate>, fee_rate: u16) -> Result<()> {
        Ok(())
    }

    /// Sets the protocol fee rate for a FusionPool.
    /// Protocol fee rate is represented as a basis point.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `protocol_fee_rate` - The rate that the pool will use to calculate protocol fees going onwards.
    ///
    /// #### Special Errors
    /// - `ProtocolFeeRateMaxExceeded` - If the provided default_protocol_fee_rate exceeds MAX_PROTOCOL_FEE_RATE.
    pub fn set_protocol_fee_rate(
        ctx: Context<SetProtocolFeeRate>,
        protocol_fee_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Sets the limit order protocol fee rate for a FusionPool.
    /// Protocol fee rate is represented as hundredths of a basis point.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `order_protocol_fee_rate` - The rate that the pool will use to calculate protocol fees going onwards.
    ///
    /// #### Special Errors
    /// - `ProtocolFeeRateMaxExceeded` - If the provided default_protocol_fee_rate exceeds MAX_PROTOCOL_FEE_RATE.
    pub fn set_order_protocol_fee_rate(
        ctx: Context<SetOrderProtocolFeeRate>,
        order_protocol_fee_rate: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Sets the reward rate for concentrated liquidity providers, generated from limit order swaps.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `clp_reward_rate` - The default reward ratio of concentrated liquidity providers to limit orders' liquidity providers
    ///
    /// #### Special Errors
    /// - `ClpRewardRateMaxExceeded` - If the provided clp_reward_rate exceeds MAX_CLP_REWARD_RATE.
    pub fn set_clp_reward_rate(ctx: Context<SetClpRewardRate>, clp_reward_rate: u16) -> Result<()> {
        Ok(())
    }

    /// Sets the fee authority for a FusionPoolConfig.
    /// The fee authority can set the fee & protocol fee rate for individual pools or
    /// set the default fee rate for newly minted pools.
    /// Only the current fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    pub fn set_fee_authority(ctx: Context<SetFeeAuthority>) -> Result<()> {
        Ok(())
    }

    /// Sets the fee authority to collect protocol fees for a FusionPoolConfig.
    /// Only the current collect protocol fee authority has permission to invoke this instruction.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can collect protocol fees in the FusionPoolConfig
    pub fn set_collect_protocol_fees_authority(
        ctx: Context<SetCollectProtocolFeesAuthority>,
    ) -> Result<()> {
        Ok(())
    }

    /// Resets the pool price to the provided value if the pool is empty.
    ///
    /// ### Authority
    /// - "fee_authority" - Set authority that can modify pool fees in the FusionPoolConfig
    ///
    /// ### Parameters
    /// - `sqrt_price` - The new sqrt_price of the pool.
    ///
    /// #### Special Errors
    /// - `ResetPriceForNonEmptyPool` - Thrown if the pool is not empty.
    pub fn reset_pool_price(ctx: Context<ResetPoolPrice>, sqrt_price: u128) -> Result<()> {
        Ok(())
    }

    /// Initializes a PositionBundle account that bundles several positions.
    /// A unique token will be minted to represent the position bundle in the users wallet.
    pub fn initialize_position_bundle(ctx: Context<InitializePositionBundle>) -> Result<()> {
        Ok(())
    }

    /// Initializes a PositionBundle account that bundles several positions.
    /// A unique token will be minted to represent the position bundle in the users wallet.
    /// Additional Metaplex metadata is appended to identify the token.
    pub fn initialize_position_bundle_with_metadata(
        ctx: Context<InitializePositionBundleWithMetadata>,
    ) -> Result<()> {
        Ok(())
    }

    /// Delete a PositionBundle account. Burns the position bundle token in the owner's wallet.
    ///
    /// ### Authority
    /// - `position_bundle_owner` - The owner that owns the position bundle token.
    ///
    /// ### Special Errors
    /// - `PositionBundleNotDeletable` - The provided position bundle has open positions.
    pub fn delete_position_bundle(ctx: Context<DeletePositionBundle>) -> Result<()> {
        Ok(())
    }

    /// Open a bundled position in a FusionPool. No new tokens are issued
    /// because the owner of the position bundle becomes the owner of the position.
    /// The position will start off with 0 liquidity.
    ///
    /// ### Authority
    /// - `position_bundle_authority` - authority that owns the token corresponding to this desired position bundle.
    ///
    /// ### Parameters
    /// - `bundle_index` - The bundle index that we'd like to open.
    /// - `tick_lower_index` - The tick specifying the lower end of the position range.
    /// - `tick_upper_index` - The tick specifying the upper end of the position range.
    ///
    /// #### Special Errors
    /// - `InvalidBundleIndex` - If the provided bundle index is out of bounds.
    /// - `InvalidTickIndex` - If a provided tick is out of bounds, out of order or not a multiple of
    ///                        the tick-spacing in this pool.
    pub fn open_bundled_position(
        ctx: Context<OpenBundledPosition>,
        bundle_index: u16,
        tick_lower_index: i32,
        tick_upper_index: i32,
    ) -> Result<()> {
        Ok(())
    }

    /// Close a bundled position in a FusionPool.
    ///
    /// ### Authority
    /// - `position_bundle_authority` - authority that owns the token corresponding to this desired position bundle.
    ///
    /// ### Parameters
    /// - `bundle_index` - The bundle index that we'd like to close.
    ///
    /// #### Special Errors
    /// - `InvalidBundleIndex` - If the provided bundle index is out of bounds.
    /// - `ClosePositionNotEmpty` - The provided position account is not empty.
    pub fn close_bundled_position(
        ctx: Context<CloseBundledPosition>,
        bundle_index: u16,
    ) -> Result<()> {
        Ok(())
    }

    /// Open a position in a FusionPool. A unique token will be minted to represent the position
    /// in the users wallet. Additional TokenMetadata extension is initialized to identify the token.
    /// Mint and TokenAccount are based on Token-2022.
    /// The position will start off with 0 liquidity.
    ///
    /// ### Parameters
    /// - `tick_lower_index` - The tick specifying the lower end of the position range.
    /// - `tick_upper_index` - The tick specifying the upper end of the position range.
    /// - `with_token_metadata_extension` - If true, the token metadata extension will be initialized.
    ///
    /// #### Special Errors
    /// - `InvalidTickIndex` - If a provided tick is out of bounds, out of order or not a multiple of
    ///                        the tick-spacing in this pool.
    pub fn open_position(
        ctx: Context<OpenPosition>,
        tick_lower_index: i32,
        tick_upper_index: i32,
        with_token_metadata_extension: bool,
    ) -> Result<()> {
        Ok(())
    }

    /// Close a position in a FusionPool. Burns the position token in the owner's wallet.
    /// Mint and TokenAccount are based on Token-2022. And Mint account will be also closed.
    ///
    /// ### Authority
    /// - "position_authority" - The authority that owns the position token.
    ///
    /// #### Special Errors
    /// - `ClosePositionNotEmpty` - The provided position account is not empty.
    pub fn close_position(ctx: Context<ClosePosition>) -> Result<()> {
        Ok(())
    }

    /// Set the position range to a new one.
    ///
    /// ### Authority
    /// - `position_authority` - The authority that owns the position token.
    ///
    /// ### Parameters
    /// - `tick_lower_index` - The tick specifying the lower index of the position.
    /// - `tick_upper_index` - The tick specifying the upper index of the position.
    pub fn set_position_range(
        ctx: Context<SetPositionRange>,
        tick_lower_index: i32,
        tick_upper_index: i32,
    ) -> Result<()> {
        Ok(())
    }

    /// Collect fees accrued for this position.
    ///
    /// ### Authority
    /// - `position_authority` - authority that owns the token corresponding to this desired position.
    pub fn collect_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectFees<'info>>,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Collect the protocol fees accrued in this FusionPool
    ///
    /// ### Authority
    /// - `collect_protocol_fees_authority` - assigned authority in the FusionPoolConfig that can collect protocol fees
    pub fn collect_protocol_fees<'info>(
        ctx: Context<'_, '_, '_, 'info, CollectProtocolFees<'info>>,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Withdraw liquidity from a position in the FusionPool. This call also updates the position's accrued fees.
    ///
    /// ### Authority
    /// - `position_authority` - authority that owns the token corresponding to this desired position.
    ///
    /// ### Parameters
    /// - `liquidity_amount` - The total amount of Liquidity the user desires to withdraw.
    /// - `token_min_a` - The minimum amount of tokenA the user is willing to withdraw.
    /// - `token_min_b` - The minimum amount of tokenB the user is willing to withdraw.
    ///
    /// #### Special Errors
    /// - `LiquidityZero` - Provided liquidity amount is zero.
    /// - `LiquidityTooHigh` - Provided liquidity exceeds u128::max.
    /// - `TokenMinSubceeded` - The required token to perform this operation subceeds the user defined amount.
    pub fn decrease_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, ModifyLiquidity<'info>>,
        liquidity_amount: u128,
        token_min_a: u64,
        token_min_b: u64,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Add liquidity to a position in the FusionPool. This call also updates the position's accrued fees.
    ///
    /// ### Authority
    /// - `position_authority` - authority that owns the token corresponding to this desired position.
    ///
    /// ### Parameters
    /// - `liquidity_amount` - The total amount of Liquidity the user is willing to deposit.
    /// - `token_max_a` - The maximum amount of tokenA the user is willing to deposit.
    /// - `token_max_b` - The maximum amount of tokenB the user is willing to deposit.
    ///
    /// #### Special Errors
    /// - `LiquidityZero` - Provided liquidity amount is zero.
    /// - `LiquidityTooHigh` - Provided liquidity exceeds u128::max.
    /// - `TokenMaxExceeded` - The required token to perform this operation exceeds the user defined amount.
    pub fn increase_liquidity<'info>(
        ctx: Context<'_, '_, '_, 'info, ModifyLiquidity<'info>>,
        liquidity_amount: u128,
        token_max_a: u64,
        token_max_b: u64,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Initializes a FusionPool account.
    ///
    /// ### Parameters
    /// - `tick_spacing` - The desired tick spacing for this pool.
    /// - `fee_rate` - The desired fee rate for this pool.
    /// - `initial_sqrt_price` - The desired initial sqrt-price for this pool
    ///
    /// #### Special Errors
    /// `InvalidTokenMintOrder` - The order of mints have to be ordered by
    /// `SqrtPriceOutOfBounds` - provided initial_sqrt_price is not between 2^-64 to 2^64
    ///
    pub fn initialize_pool(
        ctx: Context<InitializePool>,
        tick_spacing: u16,
        fee_rate: u16,
        initial_sqrt_price: u128,
    ) -> Result<()> {
        Ok(())
    }

    /// Perform a swap in this FusionPool
    ///
    /// ### Authority
    /// - "token_authority" - The authority to withdraw tokens from the input token account.
    ///
    /// ### Parameters
    /// - `amount` - The amount of input or output token to swap from (depending on amount_specified_is_input).
    /// - `other_amount_threshold` - The maximum/minimum of input/output token to swap into (depending on amount_specified_is_input).
    /// - `sqrt_price_limit` - The maximum/minimum price the swap will swap to.
    /// - `amount_specified_is_input` - Specifies the token the parameter `amount`represents. If true, the amount represents the input token of the swap.
    /// - `a_to_b` - The direction of the swap. True if swapping from A to B. False if swapping from B to A.
    ///
    /// #### Special Errors
    /// - `ZeroTradableAmount` - User provided parameter `amount` is 0.
    /// - `InvalidSqrtPriceLimitDirection` - User provided parameter `sqrt_price_limit` does not match the direction of the trade.
    /// - `SqrtPriceOutOfBounds` - User provided parameter `sqrt_price_limit` is over Whirlppool's max/min bounds for sqrt-price.
    /// - `InvalidTickArraySequence` - User provided tick-arrays are not in sequential order required to proceed in this trade direction.
    /// - `TickArraySequenceInvalidIndex` - The swap loop attempted to access an invalid array index during the query of the next initialized tick.
    /// - `TickArrayIndexOutofBounds` - The swap loop attempted to access an invalid array index during tick crossing.
    /// - `LiquidityOverflow` - Liquidity value overflowed 128bits during tick crossing.
    /// - `InvalidTickSpacing` - The swap pool was initialized with tick-spacing of 0.
    pub fn swap<'info>(
        ctx: Context<'_, '_, '_, 'info, Swap<'info>>,
        amount: u64,
        other_amount_threshold: u64,
        sqrt_price_limit: u128,
        amount_specified_is_input: bool,
        a_to_b: bool,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    /// Perform a two-hop swap in this FusionPool
    ///
    /// ### Authority
    /// - "token_authority" - The authority to withdraw tokens from the input token account.
    ///
    /// ### Parameters
    /// - `amount` - The amount of input or output token to swap from (depending on amount_specified_is_input).
    /// - `other_amount_threshold` - The maximum/minimum of input/output token to swap into (depending on amount_specified_is_input).
    /// - `amount_specified_is_input` - Specifies the token the parameter `amount`represents. If true, the amount represents the input token of the swap.
    /// - `a_to_b_one` - The direction of the swap of hop one. True if swapping from A to B. False if swapping from B to A.
    /// - `a_to_b_two` - The direction of the swap of hop two. True if swapping from A to B. False if swapping from B to A.
    /// - `sqrt_price_limit_one` - The maximum/minimum price the swap will swap to in the first hop.
    /// - `sqrt_price_limit_two` - The maximum/minimum price the swap will swap to in the second hop.
    ///
    /// #### Special Errors
    /// - `ZeroTradableAmount` - User provided parameter `amount` is 0.
    /// - `InvalidSqrtPriceLimitDirection` - User provided parameter `sqrt_price_limit` does not match the direction of the trade.
    /// - `SqrtPriceOutOfBounds` - User provided parameter `sqrt_price_limit` is over Whirlppool's max/min bounds for sqrt-price.
    /// - `InvalidTickArraySequence` - User provided tick-arrays are not in sequential order required to proceed in this trade direction.
    /// - `TickArraySequenceInvalidIndex` - The swap loop attempted to access an invalid array index during the query of the next initialized tick.
    /// - `TickArrayIndexOutofBounds` - The swap loop attempted to access an invalid array index during tick crossing.
    /// - `LiquidityOverflow` - Liquidity value overflowed 128bits during tick crossing.
    /// - `InvalidTickSpacing` - The swap pool was initialized with tick-spacing of 0.
    /// - `InvalidIntermediaryMint` - Error if the intermediary mint between hop one and two do not equal.
    /// - `DuplicateTwoHopPool` - Error if fusion_pool one & two are the same pool.
    #[allow(clippy::too_many_arguments)]
    pub fn two_hop_swap<'info>(
        ctx: Context<'_, '_, '_, 'info, TwoHopSwap<'info>>,
        amount: u64,
        other_amount_threshold: u64,
        amount_specified_is_input: bool,
        a_to_b_one: bool,
        a_to_b_two: bool,
        sqrt_price_limit_one: u128,
        sqrt_price_limit_two: u128,
        remaining_accounts_info: Option<RemainingAccountsInfo>,
    ) -> Result<()> {
        Ok(())
    }

    pub fn set_token_badge_authority(ctx: Context<SetTokenBadgeAuthority>) -> Result<()> {
        Ok(())
    }

    pub fn initialize_token_badge(ctx: Context<InitializeTokenBadge>) -> Result<()> {
        Ok(())
    }

    pub fn delete_token_badge(ctx: Context<DeleteTokenBadge>) -> Result<()> {
        Ok(())
    }
}
