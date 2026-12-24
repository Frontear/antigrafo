use anyhow::Result;

use antigrafo::*;

fn main() -> Result<()> {
  logger::init()?;

  let args = cli::parse_args();
  let files = fs::collect(args.paths());
  let exact_dupes = engine::exact::find(files);

  for duplicates in exact_dupes {
    log::info!("The following files were identified as exact duplicates:");

    for file in &duplicates {
      log::info!("  - {}", file.display());
    }

    log::info!("");
  }

  return Ok(());
}