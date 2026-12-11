use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Error, Result};
use blake3::{Hash, Hasher};
use walkdir::DirEntry;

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

// Matches all files by size, and collects into a Map.
//
// The idea here is that a file with the same size as another file has a good
// chance of being a duplicate, so we should collect them together to iterate
// over later. This reduces the number of files we have to compare against.
fn find_by_size(files: Vec<DirEntry>) -> HashMap<u64, Vec<PathBuf>> {
  log::trace!("Running stage 0 against {} files", files.len());

  let mut map = files.into_iter()
    .filter_map(|entry|
      entry.metadata()
        .map(|metadata| (metadata.len(), entry.into_path()))
        .map_err(Error::new)
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::new(), |mut map, (size, path)| {
      map.entry(size)
        .or_insert(Vec::new())
        .push(path);

      return map;
    });

  // We're looking for multiple files with the same size, as that indicates a possible duplicate.
  log::trace!("Removing files that are unique in size");
  map.retain(|_, paths| paths.len() > 1);

  // Remove any files that are size 0, there's nothing to meaningfully compare here.
  log::trace!("Removing empty files");
  map.remove(&0);

  return map;
}

// Matches all files that had the same size by hash, and collects into a Map.
//
// We only commit to doing a partial hash here, of 4 KiB worth of data or less.
// This is an inexpensive operation that can rule out false matches from the
// previous `find_by_size` scan.
fn find_by_size_and_partial_hash(files: HashMap<u64, Vec<PathBuf>>) -> HashMap<(u64, Hash), Vec<PathBuf>> {
  log::trace!("Running stage 1 against {} pairs", files.len());

  let mut map: HashMap<(u64, Hash), Vec<PathBuf>> = files
    .into_iter()
    .flat_map(|(size, files)|
      files.into_iter()
        .map(move |file| (size, file))
    )
    .filter_map(|(size, file)|
      hash_file_block(&file, 4_096)
        .map(|hash| ((size, hash), file))
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::new(), |mut map, (size_hash, file)| {
      map.entry(size_hash)
        .or_default()
        .push(file);

      return map;
    });

  // We're looking for multiple files with the same hash, as that indicates a possible duplicate.
  log::trace!("Removing files that are unique in hash");
  map.retain(|_, paths| paths.len() > 1);

  return map;
}

// Matches all files that had the same size by hash, and collects into a Map.
//
// This performs a full hash, unlike `find_by_size_and_partial_hash`. By this
// stage, the first 4 KiB match and the sizes match. Only a full hash can
// differentiate them now.
fn find_by_size_and_hash(files: HashMap<(u64, Hash), Vec<PathBuf>>) -> HashMap<(u64, Hash), Vec<PathBuf>> {
  log::trace!("Running stage 2 against {} pairs", files.len());

  let mut map: HashMap<(u64, Hash), Vec<PathBuf>> = files
    .into_iter()
    .flat_map(|((size, _), files)|
      files.into_iter()
        .map(move |file| (size, file))
    )
    .filter_map(|(size, file)|
      hash_file_block(&file, u64::MAX)
        .map(|hash| ((size, hash), file))
        .inspect_err(|err| log::error!("{:#}", err))
        .ok()
    )
    .fold(HashMap::new(), |mut map, (size_hash, file)| {
      map.entry(size_hash)
        .or_default()
        .push(file);

      return map;
    });

  // We're looking for multiple files with the same hash, as that indicates a possible duplicate.
  log::trace!("Removing files that are unique in hash");
  map.retain(|_, paths| paths.len() > 1);

  return map;
}

pub fn find_exact(files: Vec<DirEntry>) -> Vec<Vec<PathBuf>> {
  log::trace!("Finding all exact file matches");

  let size_map = find_by_size(files);
  let size_partial_hash_map = find_by_size_and_partial_hash(size_map);
  let size_hash_map = find_by_size_and_hash(size_partial_hash_map);

  return size_hash_map
    .into_values()
    .collect();
}