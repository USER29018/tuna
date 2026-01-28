use std::ops::Range;
use std::str::FromStr;

use crate::{config::Config, monitor::ProgramAccountUpdate};

use crate::{TradeDecision, TradeStrategy};
use anyhow::{anyhow, Result};
use clap::Parser;
use fusionamm_client::fetch_fusion_pool;
use fusionamm_sdk::SwapType;
use log::debug;
use rand::Rng;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use spl_generic_token::generic_token::Mint;

#[derive(Parser, Debug, Clone)]
pub struct RandomConfig {
    #[arg(long, env="RANDOM_POOL_ADDRESS", value_parser = Pubkey::from_str, default_value = "CHfRSfveGjWoq69g9LqYNPy4ZTESe5tZYLxhEs6koAxK")]
    pub pool_address: Pubkey,

    #[arg(long, env = "RANDOM_MIN_TRADE_AMOUNT", default_value = "1")]
    pub min_trade_amount: u64,

    #[arg(long, env = "RANDOM_MAX_TRADE_AMOUNT", default_value = "5")]
    pub max_trade_amount: u64,
}

pub struct RandomTradeStrategy {
    pub token_mint: Pubkey,
    pub pool_address: Pubkey,
    pub range: Range<u64>,
}

impl RandomTradeStrategy {
    pub async fn try_from_config(config: &Config) -> Result<Self> {
        // Load .env file if it exists (silently ignore if not found)
        let _ = dotenvy::dotenv();

        let random_config = RandomConfig::try_parse()?;

        let client = RpcClient::new(config.rpc_url.clone());
        let pool = fetch_fusion_pool(&client, &random_config.pool_address).map_err(|e| anyhow!("Failed to fetch fusion pool: {}", e))?;
        let token_a = client.get_account(&pool.data.token_mint_a)?;
        let token_a_decimals = Mint::unpack(token_a.data.as_slice(), &token_a.owner)
            .ok_or(anyhow!("Failed to unpack token mint"))?
            .decimals;

        let min = random_config.min_trade_amount * 10u64.pow(token_a_decimals as u32);
        let max = random_config.max_trade_amount * 10u64.pow(token_a_decimals as u32);
        let range = min..max;

        Ok(Self::new(pool.data.token_mint_a, random_config.pool_address, range))
    }

    pub fn new(token_mint: Pubkey, pool_address: Pubkey, range: Range<u64>) -> Self {
        Self {
            token_mint,
            pool_address,
            range,
        }
    }
}

impl TradeStrategy for RandomTradeStrategy {
    fn next_trade(&mut self) -> Result<Option<TradeDecision>> {
        let mut rng = rand::rng();
        let is_in_or_out = rng.random_bool(0.5);

        let amount = rng.random_range(self.range.clone());

        let swap_type = if is_in_or_out { SwapType::ExactIn } else { SwapType::ExactOut };

        Ok(Some(TradeDecision::new(self.pool_address, amount, self.token_mint, swap_type)))
    }

    fn update(&mut self, _update: ProgramAccountUpdate) -> Result<()> {
        debug!(target: "log", "Do nothing on updates");
        Ok(())
    }
}
