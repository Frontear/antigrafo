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
mod tests {
  use clap::CommandFactory;
  use proptest::prelude::*;

  use super::*;

  const ARG0: &str = env!("CARGO_PKG_NAME");
  const PATH_REGEX: &str = r"/?[0-9A-Za-z]{1,10}(/[0-9A-Za-z]{1,10}){0,4}";

  #[test]
  fn test_clap_args_valid() {
    Args::command().debug_assert();
  }

  #[test]
  fn test_empty_args_is_not_ok() {
    let _ = Args::try_parse_from([ARG0])
      .unwrap_err();
  }

  proptest! {
    #[test]
    fn test_args_identical(
      argv in prop::collection::vec(PATH_REGEX, 1..10),
    ) {
      let args = Args::try_parse_from([ARG0.to_string()].into_iter().chain(argv.clone()))
        .unwrap();

      prop_assert_eq!(args.paths, argv);
    }

    #[test]
    fn test_duplicate_args_dont_change(
      argc in 2..10_usize,
      arg in PATH_REGEX,
    ) {
      let args = Args::try_parse_from([ARG0.to_string()].into_iter().chain(vec![arg.clone(); argc]))
        .unwrap();

      prop_assert_eq!(args.paths, vec![arg; argc]);
    }
  }
}