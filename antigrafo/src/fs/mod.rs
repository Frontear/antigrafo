use std::collections::{HashMap, hash_map::Entry};
use std::path::{Path, PathBuf};

use anyhow::{Context, Error};
use file_id::FileId;
use regex::Regex;
use walkdir::WalkDir;

fn traverse(path: impl AsRef<Path>) -> impl Iterator<Item = PathBuf> {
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
    .map(|entry| entry.into_path())
    .inspect(|path| log::debug!("Found file at '{}'", path.display()));
}

pub fn collect(paths: &[PathBuf], include: &Option<Regex>, exclude: &Option<Regex>) -> Vec<PathBuf> {
  log::trace!("Collecting the following paths:");
  for path in paths {
    log::trace!("  - {}", path.display());
  }

  let mut paths: Vec<_> = paths
    .iter()
    .flat_map(traverse)
    .filter(|path|
      // If regex is not set, don't filter anything out
      include.as_ref().is_none_or(|regex|
        // Failing to convert to UTF-8 means we can't match against Regex
        path.to_str().is_none_or(|path| regex.is_match(path))
      )
    )
    .filter(|path|
      // If regex is not set, don't filter anything out
      exclude.as_ref().is_none_or(|regex|
        // Failing to convert to UTF-8 means we can't match against Regex
        path.to_str().is_none_or(|path| !regex.is_match(path))
      )
    )
    .filter_map(|path|
      file_id::get_file_id(&path)
        .with_context(|| format!("Failed to read the file id of '{}'", path.display()))
        .inspect_err(|err| log::error!("{:#}", err))
        .map(|id| (id, path))
        .ok()
    )
    .fold(HashMap::<FileId, PathBuf>::new(), |mut map, (id, path)| {
      match map.entry(id) {
        Entry::Occupied(map_entry) => {
          log::debug!("Dropping '{}' since it's a duplicate of '{}'", path.display(), map_entry.get().display());
        },
        Entry::Vacant(map_entry) => {
          map_entry.insert(path);
        },
      }

      return map;
    })
    .into_values()
    .collect();

  paths.sort();

  return paths;
}

#[cfg(test)]
mod tests;