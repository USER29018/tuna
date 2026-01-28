use chrono::{Local, Utc};
use fern::Dispatch;
use log::LevelFilter;
use serde_json::json;

pub fn setup_logging(json_format: bool) -> Result<(), fern::InitError> {
    let log_level_str = std::env::var("LOG_LEVEL").unwrap_or_default();
    let log_level: LevelFilter = match log_level_str.as_str() {
        "Off" => LevelFilter::Off,
        "Error" => LevelFilter::Error,
        "Warn" => LevelFilter::Warn,
        "Info" => LevelFilter::Info,
        "Debug" => LevelFilter::Debug,
        "Trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    };

    let stdout_dispatch = if json_format {
        Dispatch::new()
            .format(|out, message, record| {
                let msg = json!({
                    "timestamp": Utc::now().to_rfc3339(),
                    "level": record.level().to_string(),
                    "target": record.target(),
                    "message": message.to_string(),
                });
                out.finish(format_args!("{}", msg));
            })
            .level(log_level)
            .chain(std::io::stdout())
    } else {
        Dispatch::new()
            .format(|out, message, record| out.finish(format_args!("{} [{}] [{}] {}", Local::now().format("%Y-%m-%d %H:%M:%S"), record.level(), record.target(), message)))
            .level(log_level)
            .chain(std::io::stdout())
    };

    Dispatch::new().chain(stdout_dispatch).apply()?;

    Ok(())
}