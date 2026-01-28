use crate::config::Config;
use crate::monitor::ProgramAccountUpdate;
use std::ops::Range;
use std::str::FromStr;

use crate::{TradeDecision, TradeStrategy};
use anyhow::{anyhow, Result};
use clap::Parser;
use fusionamm_client::{fetch_fusion_pool, FusionPool};
use fusionamm_sdk::SwapType;
use log::info;
use rand::Rng;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use spl_generic_token::generic_token::Mint;

#[derive(Parser, Debug, Clone)]
#[command(version)]
struct SineConfig {
    #[arg(long, env="SINE_POOL_ADDRESS", value_parser = Pubkey::from_str, default_value = "CHfRSfveGjWoq69g9LqYNPy4ZTESe5tZYLxhEs6koAxK")]
    pub pool_address: Pubkey,

    #[arg(long, env="SINE_AMPLITUDE", default_value = "100000")]
    pub amplitude: u128,

    #[arg(long, env="SINE_FREQUENCY", default_value = "1000")]
    pub frequency: u64,

    #[arg(long, env="SINE_MIN_TRADE_AMOUNT", default_value = "1")]
    pub min_trade_amount: u64,

    #[arg(long, env="SINE_MAX_TRADE_AMOUNT", default_value = "5")]
    pub max_trade_amount: u64,
}

pub struct SineStrategy {
    pub token_mint: Pubkey,
    pub pool_address: Pubkey,
    pub range: Range<u64>,
    pub latest_sqrt_price: u128,
    pub amplitude: u128,
    pub frequency: u64,
    pub base: u128,
    pub start_slot: u64,
    pub latest_slot: u64,
}

impl SineStrategy {
    pub async fn try_from_config(config: &Config) -> Result<Self> {
        // Load .env file if it exists (silently ignore if not found)
        let _ = dotenvy::dotenv();

        let sine_config = SineConfig::try_parse()?;

        let client = RpcClient::new(config.rpc_url.clone());
        let pool = fetch_fusion_pool(&client, &sine_config.pool_address).map_err(|e| anyhow!("Failed to fetch fusion pool: {}", e))?;
        let token_a = client.get_account(&pool.data.token_mint_a)?;
        let token_a_decimals = Mint::unpack(token_a.data.as_slice(), &token_a.owner)
            .ok_or(anyhow!("Failed to unpack token mint"))?
            .decimals;

        let min = sine_config.min_trade_amount * 10u64.pow(token_a_decimals as u32);
        let max = sine_config.max_trade_amount * 10u64.pow(token_a_decimals as u32);
        let range = min..max;

        let start_slot = client.get_slot()?;

        let base = pool.data.sqrt_price;

        Ok(Self::new(
            pool.data.token_mint_a,
            sine_config.pool_address,
            range,
            sine_config.amplitude,
            sine_config.frequency,
            base,
            start_slot,
        ))
    }

    pub fn new(token_mint: Pubkey, pool_address: Pubkey, range: Range<u64>, amplitude: u128, frequency: u64, base: u128, start_slot: u64) -> Self {
        Self {
            token_mint,
            pool_address,
            range,
            latest_sqrt_price: base,
            amplitude,
            frequency,
            base,
            start_slot,
            latest_slot: start_slot + 1,
        }
    }
}

impl TradeStrategy for SineStrategy {
    fn next_trade(&mut self) -> Result<Option<TradeDecision>> {
        let elapsed = self.latest_slot - self.start_slot;
        let target = ((elapsed * self.frequency) as f64).sin() * self.amplitude as f64;

        let target_sqrt_price = match target {
            x if x > 0.0 => self.base + x as u128,
            x if x < 0.0 => self.base - x as u128,
            _ => {
                return Ok(None);
            }
        };

        let mut rng = rand::rng();

        let swap_type = match target_sqrt_price {
            x if x > self.latest_sqrt_price => SwapType::ExactOut,
            x if x < self.latest_sqrt_price => SwapType::ExactIn,
            _ => {
                return Ok(None);
            }
        };

        let amount = rng.random_range(self.range.clone());

        let swap_type_str = match swap_type {
            SwapType::ExactIn => "ExactIn",
            SwapType::ExactOut => "ExactOut",
        };

        info!(target: "log", "SineStrategy: \n\tTarget SQRT Price: {}, Current: {}, Amount: {}, Swap Type: {}", target_sqrt_price, self.latest_sqrt_price, amount, swap_type_str);
        Ok(Some(TradeDecision::new(self.pool_address, amount, self.token_mint, swap_type)))
    }

    fn update(&mut self, update: ProgramAccountUpdate) -> Result<()> {
        if update.account != self.pool_address {
            return Ok(());
        }

        let fusion_pool = FusionPool::from_bytes(&update.data)?;
        self.latest_sqrt_price = fusion_pool.sqrt_price;
        self.latest_slot = update.slot;

        Ok(())
    }
}
