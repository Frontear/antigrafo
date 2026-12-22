use anyhow::Result;

use antigrafo::*;

fn main() -> Result<()> {
  logger::init()?;

  let args = cli::parse_args();

  if args.paths.is_empty() {
    log::info!("No paths specified");

    return Ok(());
  }

  let files = fs::collect(args.paths);
  let exact_dupes = engine::find_exact(files);

  for files in exact_dupes {
    log::info!("The following files were identified as exact duplicates:");

    for file in files {
      log::info!("  - {}", file.display());
    }

    log::info!("");
  }

  return Ok(());
}