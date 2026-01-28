use clap::Parser;
use anyhow::{Result};
use solana_sdk::{pubkey::Pubkey, signature::Keypair};
use std::str::FromStr;

#[derive(Parser, Debug, Clone)]
#[command(version)]
pub struct Config {
    #[arg(long, env)]
    pub rpc_url: String,

    #[arg(long, env)]
    pub rpc_wss_url: String,

    #[arg(long, env, value_parser = parse_private_key)]
    pub private_key: String,

    #[arg(long, env, value_parser = Pubkey::from_str, default_value = "fUSioN9YKKSa3CUC2YUc4tPkHJ5Y6XW1yz8y6F7qWz9")]
    pub fusion_amm_program_id: Pubkey,

    #[arg(long, env, default_value = "sine")]
    pub strategy: String,
}

fn parse_private_key(value: &str) -> Result<String> {
    let bytes: Vec<u8> = serde_json::from_str(value).expect("Failed to parse array of bytes");
    let keypair = Keypair::from_bytes(bytes.as_slice()).expect("Failed to convert bytes array to keypair");
    Ok(keypair.to_base58_string())
}

impl Config {
    /// Load configuration from CLI args and environment variables
    pub fn load() -> Result<Self> {
        // Load .env file if it exists (silently ignore if not found)
        let _ = dotenvy::dotenv();
        
        let config = Self::parse();
        Ok(config)
    }

    pub fn keypair(&self) -> Keypair {
        Keypair::from_base58_string(&self.private_key)
    }
}