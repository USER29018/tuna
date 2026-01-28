use anchor_lang::prelude::*;

////////////////////////////////////////////////////////////////////////////////
// Context
////////////////////////////////////////////////////////////////////////////////

// to avoid dependencies, we use a placeholder account
#[account]
pub struct AccountPlaceholder {}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    pub system_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct InitializeTickArray<'info> {
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    #[account(mut)]
    pub tick_array: Account<'info, AccountPlaceholder>,

    pub system_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct UpdateFees<'info> {
    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    pub tick_array_lower: Account<'info, AccountPlaceholder>,
    pub tick_array_upper: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct OpenLimitOrder<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,

    pub owner: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order_token_account: Account<'info, AccountPlaceholder>,

    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub token_2022_program: Account<'info, AccountPlaceholder>,
    pub system_program: Account<'info, AccountPlaceholder>,
    pub associated_token_program: Account<'info, AccountPlaceholder>,

    pub metadata_update_auth: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct IncreaseLimitOrder<'info> {
    pub limit_order_authority: Signer<'info>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order: Account<'info, AccountPlaceholder>,

    pub limit_order_token_account: Account<'info, AccountPlaceholder>,

    pub token_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array: Account<'info, AccountPlaceholder>,

    pub token_program: Account<'info, AccountPlaceholder>,
    pub memo_program: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_a or token_mint_b
}

#[derive(Accounts)]
pub struct DecreaseLimitOrder<'info> {
    pub limit_order_authority: Signer<'info>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order: Account<'info, AccountPlaceholder>,

    pub limit_order_token_account: Account<'info, AccountPlaceholder>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_owner_account_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array: Account<'info, AccountPlaceholder>,

    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,

    pub memo_program: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_a or token_mint_b
}

#[derive(Accounts)]
pub struct CloseLimitOrder<'info> {
    pub limit_order_authority: Signer<'info>,

    #[account(mut)]
    pub receiver: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub limit_order_token_account: Account<'info, AccountPlaceholder>,

    pub token_2022_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct SetDefaultProtocolFeeRate<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetDefaultOrderProtocolFeeRate<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetDefaultClpRewardRate<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetFeeRate<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetProtocolFeeRate<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetOrderProtocolFeeRate<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetClpRewardRate<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetFeeAuthority<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,

    /// CHECK: safe, the account that will be new authority can be arbitrary
    pub new_fee_authority: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct SetCollectProtocolFeesAuthority<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub collect_protocol_fees_authority: Signer<'info>,

    pub new_collect_protocol_fees_authority: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct ResetPoolPrice<'info> {
    pub fee_authority: Signer<'info>,

    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct InitializePositionBundle<'info> {
    #[account(mut)]
    pub position_bundle: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_token_account: Account<'info, AccountPlaceholder>,

    pub position_bundle_owner: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    pub token_program: Account<'info, AccountPlaceholder>,
    pub system_program: Account<'info, AccountPlaceholder>,
    pub rent: Account<'info, AccountPlaceholder>,
    pub associated_token_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct InitializePositionBundleWithMetadata<'info> {
    #[account(mut)]
    pub position_bundle: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_metadata: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_token_account: Account<'info, AccountPlaceholder>,

    pub position_bundle_owner: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    pub metadata_update_auth: Account<'info, AccountPlaceholder>,

    pub token_program: Account<'info, AccountPlaceholder>,
    pub system_program: Account<'info, AccountPlaceholder>,
    pub rent: Account<'info, AccountPlaceholder>,
    pub associated_token_program: Account<'info, AccountPlaceholder>,

    pub metadata_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct DeletePositionBundle<'info> {
    #[account(mut)]
    pub position_bundle: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle_token_account: Account<'info, AccountPlaceholder>,

    pub position_bundle_owner: Signer<'info>,

    #[account(mut)]
    pub receiver: Account<'info, AccountPlaceholder>,

    pub token_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct OpenBundledPosition<'info> {
    #[account(mut)]
    pub bundled_position: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle: Account<'info, AccountPlaceholder>,

    pub position_bundle_token_account: Account<'info, AccountPlaceholder>,

    pub position_bundle_authority: Signer<'info>,

    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    pub system_program: Account<'info, AccountPlaceholder>,
    pub rent: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct CloseBundledPosition<'info> {
    #[account(mut)]
    pub bundled_position: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_bundle: Account<'info, AccountPlaceholder>,

    pub position_bundle_token_account: Account<'info, AccountPlaceholder>,

    pub position_bundle_authority: Signer<'info>,

    #[account(mut)]
    pub receiver: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct OpenPosition<'info> {
    #[account(mut)]
    pub funder: Signer<'info>,

    pub owner: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_mint: Signer<'info>,

    #[account(mut)]
    pub position_token_account: Account<'info, AccountPlaceholder>,

    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub token_2022_program: Account<'info, AccountPlaceholder>,
    pub system_program: Account<'info, AccountPlaceholder>,
    pub associated_token_program: Account<'info, AccountPlaceholder>,

    pub metadata_update_auth: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct ClosePosition<'info> {
    pub position_authority: Signer<'info>,

    #[account(mut)]
    pub receiver: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_token_account: Account<'info, AccountPlaceholder>,

    pub token_2022_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct SetPositionRange<'info> {
    pub position_authority: Signer<'info>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub position_token_account: Account<'info, AccountPlaceholder>,

    pub fusion_pool: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct CollectFees<'info> {
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub position_authority: Signer<'info>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    pub position_token_account: Account<'info, AccountPlaceholder>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_owner_account_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,

    pub memo_program: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_a
    // - accounts for transfer hook program of token_mint_b
}

#[derive(Accounts)]
pub struct CollectProtocolFees<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub collect_protocol_fees_authority: Signer<'info>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_destination_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_destination_b: Account<'info, AccountPlaceholder>,

    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,
    pub memo_program: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_a
    // - accounts for transfer hook program of token_mint_b
}

#[derive(Accounts)]
pub struct ModifyLiquidity<'info> {
    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,

    pub memo_program: Account<'info, AccountPlaceholder>,

    pub position_authority: Signer<'info>,

    #[account(mut)]
    pub position: Account<'info, AccountPlaceholder>,

    pub position_token_account: Account<'info, AccountPlaceholder>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_owner_account_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_lower: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub tick_array_upper: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_a
    // - accounts for transfer hook program of token_mint_b
}

#[derive(Accounts)]
pub struct InitializePool<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    pub token_badge_a: Account<'info, AccountPlaceholder>,

    pub token_badge_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Signer<'info>,

    #[account(mut)]
    pub token_vault_b: Signer<'info>,

    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,

    pub system_program: Account<'info, AccountPlaceholder>,
    pub rent: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct Swap<'info> {
    pub token_program_a: Account<'info, AccountPlaceholder>,
    pub token_program_b: Account<'info, AccountPlaceholder>,

    pub memo_program: Account<'info, AccountPlaceholder>,

    pub token_authority: Signer<'info>,

    #[account(mut)]
    pub fusion_pool: Account<'info, AccountPlaceholder>,

    pub token_mint_a: Account<'info, AccountPlaceholder>,
    pub token_mint_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_owner_account_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_a: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_b: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_0: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_1: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_2: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct TwoHopSwap<'info> {
    #[account(mut)]
    pub fusion_pool_one: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub fusion_pool_two: Account<'info, AccountPlaceholder>,

    pub token_mint_input: Account<'info, AccountPlaceholder>,
    pub token_mint_intermediate: Account<'info, AccountPlaceholder>,
    pub token_mint_output: Account<'info, AccountPlaceholder>,

    pub token_program_input: Account<'info, AccountPlaceholder>,
    pub token_program_intermediate: Account<'info, AccountPlaceholder>,
    pub token_program_output: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_owner_account_input: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_one_input: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_one_intermediate: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_vault_two_intermediate: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_vault_two_output: Account<'info, AccountPlaceholder>,
    #[account(mut)]
    pub token_owner_account_output: Account<'info, AccountPlaceholder>,

    pub token_authority: Signer<'info>,

    #[account(mut)]
    pub tick_array_one_0: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_one_1: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_one_2: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_two_0: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_two_1: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub tick_array_two_2: Account<'info, AccountPlaceholder>,

    pub memo_program: Account<'info, AccountPlaceholder>,
    // remaining accounts
    // - accounts for transfer hook program of token_mint_input
    // - accounts for transfer hook program of token_mint_intermediate
    // - accounts for transfer hook program of token_mint_output
    // - supplemental TickArray accounts for fusion_pool_one
    // - supplemental TickArray accounts for fusion_pool_two
}

#[derive(Accounts)]
pub struct SetTokenBadgeAuthority<'info> {
    #[account(mut)]
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub fee_authority: Signer<'info>,

    pub new_token_badge_authority: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct InitializeTokenBadge<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub token_badge_authority: Signer<'info>,

    pub token_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_badge: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub funder: Signer<'info>,

    pub system_program: Account<'info, AccountPlaceholder>,
}

#[derive(Accounts)]
pub struct DeleteTokenBadge<'info> {
    pub fusion_pools_config: Account<'info, AccountPlaceholder>,

    pub token_badge_authority: Signer<'info>,

    pub token_mint: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub token_badge: Account<'info, AccountPlaceholder>,

    #[account(mut)]
    pub receiver: Account<'info, AccountPlaceholder>,
}
