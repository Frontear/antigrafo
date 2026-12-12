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
mod tests {
  use std::fmt::Arguments;

  use super::*;

  fn build_metadata<'a>(level: Level) -> Metadata<'a> {
    return Metadata::builder()
      .level(level)
      .build();
  }

  fn build_record<'a>(level: Level, args: Arguments<'a>) -> Record<'a> {
    return Record::builder()
      .level(level)
      .args(args)
      .build();
  }

  #[test]
  fn test_enabled() {
    assert!(LOGGER.enabled(&build_metadata(Level::Error)));
    assert!(LOGGER.enabled(&build_metadata(Level::Warn)));
    assert!(LOGGER.enabled(&build_metadata(Level::Info)));
    assert_eq!(LOGGER.enabled(&build_metadata(Level::Debug)), cfg!(debug_assertions));
    assert_eq!(LOGGER.enabled(&build_metadata(Level::Trace)), cfg!(debug_assertions));
  }

  #[test]
  fn test_log_prints_when_enabled() {
    for level in Level::iter() {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("Hello")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), if LOGGER.enabled(&build_metadata(level)) {
        format!("[{}/{}]: Hello\n", NAME, level)
      } else {
        "".to_string()
      });
    }
  }

  #[test]
  fn test_log_format() {
    for level in Level::iter().filter(|level| *level <= LEVEL) {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("Hello")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), format!("[{}/{}]: Hello\n", NAME, level));
    }
  }

  #[test]
  fn test_log_empty_string() {
    for level in Level::iter().filter(|level| *level <= LEVEL) {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), "\n");
    }
  }

  #[test]
  fn test_log_multiline_gets_prefix() {
    for level in Level::iter().filter(|level| *level <= LEVEL) {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("Hello\nHi")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), format!("[{0}/{1}]: Hello\n[{0}/{1}]: Hi\n", NAME, level));
    }
  }

  #[test]
  fn test_log_empty_multiline_no_prefix() {
    for level in Level::iter().filter(|level| *level <= LEVEL) {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("Hello\n\n\nHi")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), format!("[{0}/{1}]: Hello\n\n\n[{0}/{1}]: Hi\n", NAME, level));
    }
  }

  #[test]
  fn test_log_multiple_newlines_end_are_trimmed() {
    for level in Level::iter().filter(|level| *level <= LEVEL) {
      let mut writer = Vec::new();

      log_helper(&LOGGER, &build_record(level, format_args!("Hello\nHi\n\n\n\n\n\n\n")), &mut writer);
      assert_eq!(str::from_utf8(&writer).unwrap(), format!("[{0}/{1}]: Hello\n[{0}/{1}]: Hi\n", NAME, level));
    }
  }
}