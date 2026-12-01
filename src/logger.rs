use std::error::Error;

use tracing_appender::{
    non_blocking::{self, WorkerGuard},
    rolling::{Builder, Rotation},
};

pub fn init() -> Result<WorkerGuard, Box<dyn Error>> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;

    let log_dir_path = std::path::Path::new(&local_app_data);
    let log_dir = log_dir_path.join("mchose_battery");

    std::fs::create_dir_all(&log_dir)?;

    let appender = Builder::new()
        .rotation(Rotation::DAILY)
        .filename_prefix("mchose")
        .filename_suffix("log")
        .max_log_files(7)
        .build(log_dir)?;

    let (writer, guard) = non_blocking::NonBlocking::new(appender);

    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_max_level(tracing::Level::INFO)
        .with_ansi(false)
        .try_init()
        .map_err(std::io::Error::other)?;

    Ok(guard)
}
