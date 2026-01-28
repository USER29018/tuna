use crate::monitor::ProgramAccountUpdate;
use crate::{config::Config, monitor::ProgramMonitor};
use anyhow::{bail, Result};
use fusionamm_sdk::swap_instructions;
use fusionamm_sdk::SwapType;
use fusionamm_tx_sender::{send_smart_transaction, SmartTxConfig};
use log::debug;
use log::{error, info};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signer::Signer;
use tokio::task::JoinHandle;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::time::Duration;

pub trait TradeStrategy {
    fn update(&mut self, update: ProgramAccountUpdate) -> Result<()>;
    fn next_trade(&mut self) -> Result<Option<TradeDecision>>;
}

#[derive(Debug, Clone)]
pub struct TradeDecision {
    #[allow(dead_code)]
    pub pool: Pubkey,
    pub amount: u64,
    pub token: Pubkey,
    pub swap_type: SwapType,
}

impl TradeDecision {
    pub fn new(pool: Pubkey, amount: u64, token: Pubkey, swap_type: SwapType) -> Self {
        Self {
            pool,
            amount,
            token,
            swap_type,
        }
    }
}

pub async fn run(strategy: Box<dyn TradeStrategy + Send + Sync + 'static>, config: Config) -> Result<()> {
    let config = Arc::new(config);
    let rpc = Arc::new(RpcClient::new(config.rpc_url.clone()));
    info!(target: "log", "Configuration loaded successfully");

    // Create pool monitor
    let program_monitor = ProgramMonitor::from_config(&config);

    let strategy = Arc::new(Mutex::new(strategy));

    let strategy_monitor = strategy.clone();
    let strategy_trade = strategy.clone();

    // Start monitor as a Tokio task
    let monitor_handle = tokio::spawn(program_monitor.start_program_monitoring(move |update| strategy_monitor.lock().unwrap().update(update)));

    info!(target: "log", "Monitor task spawned");

    let trade_handle: JoinHandle<Result<()>> = tokio::spawn(async move {
        // Main trading loop
        loop {
            debug!(target: "log", "Waiting for next trade opportunity...");
            let Ok(trade_decision) = strategy_trade.lock().unwrap().next_trade() else {
                bail!("Strategy error");
            };

            let Some(trade_decision) = trade_decision else {
                debug!(target: "log", "No trade decision");
                continue;
            };

            let instructions = match swap_instructions(
                rpc.get_inner_client(),
                trade_decision.pool,
                trade_decision.amount,
                trade_decision.token,
                trade_decision.swap_type,
                Some(100u16),
                Some(config.keypair().pubkey()),
            ).await {
                Ok(instr) => instr,
                Err(e) => {
                    error!(target: "log", "Failed to get swap instructions: {}", e);
                    continue;
                }
            };

            info!(target: "log", "Sending transaction: {} {}", trade_decision.amount, trade_decision.token);

            if let Err(e) = send_smart_transaction(
                rpc.get_inner_client(),
                vec![Arc::new(config.keypair())],
                &config.keypair().pubkey(),
                instructions.instructions,
                vec![],
                SmartTxConfig {
                    priority_fee: None,
                    jito: None,
                    default_compute_unit_limit: 800_000,
                    ingore_simulation_error: false,
                    transaction_timeout: Some(Duration::from_secs(5)),
                },
            )
            .await
            {
                error!(target: "log", "Failed to send transaction: {}", e);
            }
        }
    });

    tokio::select! {
        _ = monitor_handle => {
            bail!("Monitor task finished");
        }
        _ = trade_handle => {
            bail!("Trade task finished");
        }
    }
}
