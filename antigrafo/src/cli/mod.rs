use std::path::PathBuf;

use clap::Parser;

/// Extremely efficient duplicate file checker
#[derive(Debug, Parser)]
#[command(version)]
pub struct Args {
  /// Search these paths for duplicate files
  #[arg(name = "PATH", required = true)]
  paths: Vec<PathBuf>,
}

impl Args {
  pub fn paths(&self) -> &[PathBuf] {
    return &self.paths;
  }
}

pub fn parse_args() -> Args {
  log::trace!("Parsing args");

  return Args::parse();
}

#[cfg(test)]
mod tests;