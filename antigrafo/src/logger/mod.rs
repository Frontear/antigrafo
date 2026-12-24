use std::io::{self, Write};

use anyhow::{Context, Result};
use log::{Level, Log, Metadata, Record};

const NAME: &str = env!("CARGO_PKG_NAME");
const LEVEL: Level = if cfg!(debug_assertions) { Level::Trace } else { Level::Info };

static LOGGER: Logger = Logger {
};

struct Logger;

fn log_helper(logger: &Logger, record: &Record, writer: &mut impl Write) {
  if !logger.enabled(record.metadata()) {
    return;
  }

  let prefix = format!("[{}/{}]:", NAME, record.level());
  let entry = record.args().to_string();
  let entry = entry.trim_end();

  if entry.is_empty() {
    let _ = writeln!(writer, "");

    return;
  }

  for line in entry.lines() {
    // Completely empty lines should not have a prefix, it looks weird.
    if line.is_empty() {
      let _ = writeln!(writer, "");

      continue;
    }

    let _ = writeln!(writer, "{} {}", prefix, line);
  }
}

impl Log for Logger {
  fn enabled(&self, metadata: &Metadata) -> bool {
    return metadata.level() <= LEVEL;
  }

  fn log(&self, record: &Record) {
    log_helper(self, record, &mut io::stderr().lock());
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

#[cfg(test)]
mod tests;