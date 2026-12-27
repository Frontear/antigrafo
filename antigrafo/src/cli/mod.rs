use std::path::PathBuf;

use clap::Parser;
use regex::Regex;

/// Extremely efficient duplicate file checker
#[derive(Debug, Parser)]
#[command(version)]
pub struct Args {
  /// Search these paths for duplicate files
  #[arg(name = "PATH", required = true)]
  paths: Vec<PathBuf>,

  /// Found paths that match this regex are included in the check
  #[arg(short, long)]
  include: Option<Regex>,

  /// Found paths that match this regex are excluded from the check
  #[arg(short, long)]
  exclude: Option<Regex>,
}

impl Args {
  pub fn paths(&self) -> &[PathBuf] {
    return &self.paths;
  }

  pub fn include(&self) -> Option<&Regex> {
    return self.include.as_ref();
  }

  pub fn exclude(&self) -> Option<&Regex> {
    return self.exclude.as_ref();
  }
}

pub fn parse_args() -> Args {
  log::trace!("Parsing args");

  return Args::parse();
}

#[cfg(test)]
mod tests;