use std::path::PathBuf;

use clap::Parser;

/// Extremely efficient duplicate file checker
#[derive(Debug, Parser)]
#[command(version)]
pub struct Args {
  /// Search these paths for duplicate files
  #[arg(name = "PATH")]
  pub paths: Vec<PathBuf>,
}

pub fn parse() -> Args {
  log::trace!("Parsing args");

  return Args::parse();
}