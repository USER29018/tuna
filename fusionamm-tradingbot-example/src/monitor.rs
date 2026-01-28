use anyhow::Result;
use crate::config::Config;
use futures::StreamExt;
use log::{debug, error, info, warn};
use solana_account_decoder::{UiAccountEncoding};
use solana_client::nonblocking::pubsub_client::PubsubClient;
use solana_client::rpc_config::{RpcAccountInfoConfig, RpcProgramAccountsConfig};
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub struct ProgramAccountUpdate {
    #[allow(dead_code)]
    pub account: Pubkey,
    #[allow(dead_code)]
    pub data: Vec<u8>,
    #[allow(dead_code)]
    pub slot: u64,
}

#[derive(Clone)]
pub struct ProgramMonitor {
    program_id: Pubkey,
    rpc_ws_url: String,
}

impl ProgramMonitor {
    pub fn from_config(config: &Config) -> Self {
        Self {
            program_id: config.fusion_amm_program_id,
            rpc_ws_url: config.rpc_wss_url.clone(),
        }
    }

    /// Start WebSocket stream to monitor pool account changes
    pub fn start_program_monitoring(&self, on_update: impl Fn(ProgramAccountUpdate) -> Result<()> + Send + 'static) -> JoinHandle<()> {
        let config = self.clone();
        tokio::spawn(async move {
            loop {
                info!(target: "log", "Connecting to WebSocket: {}", config.rpc_ws_url);

                // Connect to WebSocket
                let wss_client = match PubsubClient::new(&config.rpc_ws_url).await {
                    Ok(client) => client,
                    Err(e) => {
                        error!(target: "log", "Failed to connect to WebSocket: {}", e);
                        sleep(Duration::from_secs(5)).await;
                        continue;
                    }
                };

                info!(target: "log", "WebSocket connected successfully");

                let tuna_program_config = RpcProgramAccountsConfig {
                    filters: None,
                    account_config: RpcAccountInfoConfig {
                        encoding: Some(UiAccountEncoding::Base64),
                        data_slice: None, //Some(UiDataSliceConfig { offset: 0, length: 0 }),
                        commitment: Some(CommitmentConfig::confirmed()),
                        min_context_slot: None,
                    },
                    with_context: Some(false),
                    sort_results: Some(false),
                };

                let (mut stream, _) = wss_client
                    .program_subscribe(&config.program_id, Some(tuna_program_config))
                    .await
                    .expect("Failed to subscribe to program");

                loop {
                    debug!(target: "log", "Waiting for next message...");

                    let Some(response) = stream.next().await else {
                        error!(target: "log", "Closed stream, closing loop...");
                        break;
                    };

                    let Ok(account) = Pubkey::from_str(&response.value.pubkey) else {
                        warn!(target: "log", "Failed to parse pubkey?..");
                        continue;
                    };

                    let Some(_space) = response.value.account.space else {
                        warn!(target: "log", "No space found, skipping...");
                        continue;
                    };

                    let Some(data) = response.value.account.data.decode() else {
                        warn!(target: "log", "Failed to decode account data?..");
                        continue;
                    };

                    debug!(target: "log", "Got program update: {} {}", account, response.context.slot);

                    if let Err(e) = on_update(ProgramAccountUpdate {
                        account,
                        data,
                        slot: response.context.slot,
                    }) {
                        error!(target: "log", "Failed to handle update: {}", e);
                        continue;
                    }
                }

                warn!(target: "log", "WebSocket connection lost, reconnecting...");
                sleep(Duration::from_secs(1)).await;
            }
        })
    }
}
