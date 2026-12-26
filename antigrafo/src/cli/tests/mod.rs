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
fn test_zero_paths_is_not_ok() {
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

    prop_assert_eq!(args.paths(), argv);
    assert!(args.include().is_none());
    assert!(args.exclude().is_none());
  }

  #[test]
  fn test_duplicate_args_dont_change(
    argc in 2..10_usize,
    arg in PATH_REGEX,
  ) {
    let args = Args::try_parse_from([ARG0.to_string()].into_iter().chain(vec![arg.clone(); argc]))
      .unwrap();

    prop_assert_eq!(args.paths(), vec![arg; argc]);
    assert!(args.include().is_none());
    assert!(args.exclude().is_none());
  }
}

#[test]
fn test_short_include_regex() {
  let args = Args::try_parse_from([ARG0, "/", "-i", ".*"])
    .unwrap();

  assert_eq!(args.paths(), vec!["/".to_string()]);
  assert!(args.include().is_some());
  assert!(args.exclude().is_none());
}

#[test]
fn test_long_include_regex() {
  let args = Args::try_parse_from([ARG0, "/", "--include", ".*"])
    .unwrap();

  assert_eq!(args.paths(), vec!["/".to_string()]);
  assert!(args.include().is_some());
  assert!(args.exclude().is_none());
}

#[test]
fn test_short_exclude_regex() {
  let args = Args::try_parse_from([ARG0, "/", "-e", ".*"])
    .unwrap();

  assert_eq!(args.paths(), vec!["/".to_string()]);
  assert!(args.include().is_none());
  assert!(args.exclude().is_some());
}

#[test]
fn test_long_exclude_regex() {
  let args = Args::try_parse_from([ARG0, "/", "--exclude", ".*"])
    .unwrap();

  assert_eq!(args.paths(), vec!["/".to_string()]);
  assert!(args.include().is_none());
  assert!(args.exclude().is_some());
}