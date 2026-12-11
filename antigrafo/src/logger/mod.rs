use anyhow::{Context, Result};
use log::{Level, Log, Metadata, Record};

const NAME: &str = env!("CARGO_PKG_NAME");
const LEVEL: Level = if cfg!(debug_assertions) { Level::Trace } else { Level::Info };

static LOGGER: Logger = Logger {
};

struct Logger;

impl Log for Logger {
  fn enabled(&self, metadata: &Metadata) -> bool {
    return metadata.level() <= LEVEL;
  }

  fn log(&self, record: &Record) {
    if self.enabled(record.metadata()) {
      eprintln!("[{}/{}]: {}", NAME, record.level(), record.args());
    }
  }

  fn flush(&self) {
  }
}

pub fn init() -> Result<()> {
  log::set_logger(&LOGGER)
    .context("Failed to initialize logger implementation")?;
  log::set_max_level(LEVEL.to_level_filter());

  return Ok(());
}