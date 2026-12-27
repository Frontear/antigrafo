use anyhow::Result;

use antigrafo::*;

fn main() -> Result<()> {
  logger::init()?;

  let args = cli::parse_args();
  let files = fs::collect(args.paths(), args.include(), args.exclude());
  let exact_dupes = engine::exact::find(files);

  if exact_dupes.is_empty() {
    return Ok(());
  }

  println!("The following files were identified as exact duplicates:");

  for (i, duplicates) in exact_dupes.iter().enumerate() {
    println!("  Group {}:", i + 1);

    for file in duplicates.paths() {
      println!("    - {}", file.display());
    }

    println!();
  }

  return Ok(());
}