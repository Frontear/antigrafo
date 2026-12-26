use std::{collections::HashMap, fs::File, io::Read, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use blake3::{Hash, Hasher};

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

// Collect files by matching them by size as candidates for being duplicates.
//
// This is a pre-optimization step to reduce the potential candidates by first
// grouping files that have identical sizes. If they are identical, they are
// potentially duplicates, otherwise it's not a candidate. This is an extremely
// cheap check and massively reduces the amount of candidates.
fn collect_by_size(files: Vec<PathBuf>) -> Vec<(u64, Vec<PathBuf>)> {
  log::trace!("Finding all files with identical sizes");

  let mut map = files.into_iter()
    .filter_map(|path|
      path.metadata()
        .with_context(|| format!("Failed to read metadata of '{}'", path.display()))
        .inspect_err(|err| log::error!("{:#}", err))
        .map(|meta| (meta.len(), path))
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

// Collect files whose `n` bytes hash identically, aka are byte identical.
//
// Technically it reads _up to_ `n` bytes, and hashes them. If they are
// identical, that means that they are duplicate candidates. Files are still
// returned as a tuple of size + paths, but the paths that did not match
// the `n` bytes are removed.
fn collect_by_hash(files: Vec<(u64, Vec<PathBuf>)>, partial: bool) -> Vec<(u64, Vec<PathBuf>)> {
  let n = if partial { 4_096 } else { u64::MAX };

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

/// A three-step process to finding duplicate files.
///
/// 1. Find files that have identical sizes
/// 2. Reduce the matches by comparing the first 4096 bytes, which is cheap
/// 3. Further reduce the matches by comparing the full contents
///
/// Each step is intended to reduce the number of files, which massively reduces
/// the amount of work needed to be done to find duplicates.
///
/// Everything is sorted to ensure a consistent order.
pub fn find(files: Vec<PathBuf>) -> Vec<DuplicateGroup> {
  log::trace!("Finding all files that are exact matches");

  let by_size = collect_by_size(files);
  let by_partial_hash = collect_by_hash(by_size, true);
  let by_full_hash = collect_by_hash(by_partial_hash, false);

  let mut files: Vec<_> = by_full_hash.into_iter()
    .map(|(_, paths)| paths)
    .map(|mut paths| {
      paths.sort();

      return paths;
    })
    .collect();

  files.sort();

  return files.into_iter()
    .map(|paths| DuplicateGroup { paths })
    .collect();
}

#[cfg(test)]
mod tests;