use std::path::PathBuf;

use anyhow::Error;
use walkdir::{self, DirEntry, WalkDir};

fn traverse(path: PathBuf) -> impl Iterator<Item = DirEntry> {
  log::trace!("Traversing '{}' with WalkDir", path.display());

  return WalkDir::new(path)
    .follow_links(true)
    .into_iter()
    .flat_map(|entry|
      entry
        .map_err(Error::new)
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .filter(|entry| entry.file_type().is_file())
    .inspect(|entry| log::debug!("Found file at '{}'", entry.path().display()));
}

pub fn collect(paths: Vec<PathBuf>) -> Vec<DirEntry> {
  log::trace!("Collecting the following paths:");
  for path in paths.iter() {
    log::trace!("  - {}", path.display());
  }

  return paths
    .into_iter()
    .flat_map(|path| traverse(path))
    .collect();
}