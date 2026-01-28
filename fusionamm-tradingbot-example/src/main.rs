mod bot;
mod config;
mod logger;
mod monitor;
mod strategies;

use anyhow::Result;
use dotenvy::dotenv;

pub use bot::*;

async fn main_loop() -> Result<()> {
    let config = config::Config::load()?;

    let strategy: Box<dyn TradeStrategy + Send + Sync + 'static> = match config.strategy.as_str() {
        "random" => {
            Box::new(strategies::random::RandomTradeStrategy::try_from_config(&config).await?)
        },
        "sine" => {
            Box::new(strategies::sine::SineStrategy::try_from_config(&config).await?)
        },
        _ => {
            panic!("Invalid strategy");
        }
    };

    run(strategy, config).await?;
    Ok(())
}

fn main() {
    dotenv().ok();

    let json_format = std::env::var("LOG_TO_JSON").is_ok_and(|v| v != "false");

    if let Err(e) = logger::setup_logging(json_format) {
        eprintln!("Failed to setup logging: {}", e);
        std::process::exit(1);
    }

    log_panics::init();

    let _ = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async {
        main_loop().await.inspect_err(|e| {
            log::error!(target: "log", "FATAL ERROR: {}", e);
            std::process::exit(1);
        })
    });
}
