use std::collections::{HashMap, hash_map::Entry};
use std::path::{Path, PathBuf};

use anyhow::Error;
use file_id::FileId;
use walkdir::{self, DirEntry, WalkDir};

fn traverse(path: impl AsRef<Path>) -> impl Iterator<Item = DirEntry> {
  log::trace!("Traversing '{}' with WalkDir", path.as_ref().display());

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

pub fn collect(paths: &[PathBuf]) -> Vec<DirEntry> {
  log::trace!("Collecting the following paths:");
  for path in paths {
    log::trace!("  - {}", path.display());
  }

  return paths
    .iter()
    .flat_map(traverse)
    .filter_map(|entry|
      file_id::get_file_id(entry.path())
        .map(|id| (id, entry))
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::<FileId, DirEntry>::new(), |mut map, (id, entry)| {
      match map.entry(id) {
        Entry::Occupied(map_entry) => {
          log::debug!("Dropping '{}' since it's a duplicate of '{}'", entry.path().display(), map_entry.get().path().display());
        },
        Entry::Vacant(map_entry) => {
          map_entry.insert(entry);
        },
      }

      return map;
    })
    .into_values()
    .collect();
}

#[cfg(test)]
mod tests;