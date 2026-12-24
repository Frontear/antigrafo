use std::{collections::HashMap, fs::File, io::Read, path::Path};

use anyhow::{Context, Error, Result};
use blake3::{Hash, Hasher};
use walkdir::DirEntry;

use super::DuplicateGroup;

fn hash_file_block(path: &Path, size: u64) -> Result<Hash> {
  log::trace!("Hashing up to '{}' bytes of '{}'", size, path.display());

  let mut hash = Hasher::new();
  let take = File::open(path)
    .with_context(|| format!("Opening '{}' failed", path.display()))?
    .take(size);

  hash.update_reader(take)
    .with_context(|| format!("Failed to hash file at '{}'", path.display()))?;

  return Ok(hash.finalize());
}

fn collect_by_size(files: Vec<DirEntry>) -> Vec<(u64, DuplicateGroup)> {
  log::trace!("Finding all files with identical sizes");

  let mut map = files.into_iter()
    .filter_map(|entry|
      entry.metadata()
        .map(|meta| (meta.len(), entry.into_path()))
        .map_err(Error::new)
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::new(), |mut acc, (size, path)| {
      acc.entry(size)
        .or_insert(Vec::new())
        .push(path);

      return acc;
    });

  // We're looking for multiple files with the same size, as that indicates a possible duplicate.
  log::trace!("Removing files that are unique in size");
  map.retain(|_, paths| paths.len() > 1);

  // Remove any files that are size 0, there's nothing to meaningfully compare here.
  log::trace!("Removing empty files");
  map.remove(&0);

  return map.into_iter()
    .collect();
}

fn collect_by_hash_n(files: Vec<(u64, DuplicateGroup)>, n: u64) -> Vec<(u64, DuplicateGroup)> {
  log::trace!("Finding all files with identical bytes up to {n}");

  let mut map = files
    .into_iter()
    .flat_map(|(size, files)|
      files.into_iter()
        .map(move |file| (size, file))
    )
    .filter_map(|(size, file)|
      hash_file_block(&file, n)
        .map(|hash| ((size, hash), file))
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::new(), |mut map, (size_hash, file)| {
      map.entry(size_hash)
        .or_insert(Vec::new())
        .push(file);

      return map;
    });

  // We're looking for multiple files with the same hash, as that indicates a possible duplicate.
  log::trace!("Removing files that are unique in hash");
  map.retain(|_, paths| paths.len() > 1);

  return map.into_iter()
    .map(|((size, _), paths)| (size, paths))
    .collect();
}

pub fn find(files: Vec<DirEntry>) -> Vec<DuplicateGroup> {
  log::trace!("Finding all files that are exact matches");

  let by_size = collect_by_size(files);
  let by_partial_hash = collect_by_hash_n(by_size, 4_096);
  let by_full_hash = collect_by_hash_n(by_partial_hash, u64::MAX);

  return by_full_hash.into_iter()
    .map(|(_, paths)| paths)
    .collect();
}