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
fn collect_by_size(files: Vec<PathBuf>) -> Vec<(u64, DuplicateGroup)> {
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
  let by_partial_hash = collect_by_hash_n(by_size, 4_096);
  let by_full_hash = collect_by_hash_n(by_partial_hash, u64::MAX);

  let mut files: Vec<_> = by_full_hash.into_iter()
    .map(|(_, paths)| paths)
    .map(|mut paths| {
      paths.sort();

      return paths;
    })
    .collect();

  files.sort();

  return files;
}

#[cfg(test)]
mod tests {
  use std::fs;

  use tempfile::NamedTempFile;

  use super::*;

  #[test]
  fn test_hash_nonexistent_path() {
    hash_file_block(Path::new("/foo-bar-baz"), 4_096).unwrap_err();
    hash_file_block(Path::new("/foo-bar-baz"), u64::MAX).unwrap_err();
  }

  #[test]
  fn test_hash_zero_bytes() {
    let file = NamedTempFile::new().unwrap();
    let hash = hash_file_block(file.path(), 4_096).unwrap();

    assert_eq!(hash, blake3::hash(b""));
  }

  #[test]
  fn test_hash_less_bytes() {
    let file = NamedTempFile::new().unwrap();
    let content = b"Hello";

    fs::write(file.path(), content).unwrap();

    let hash = hash_file_block(file.path(), 4_096).unwrap();

    assert_eq!(hash, blake3::hash(content));
  }

  #[test]
  fn test_hash_more_bytes() {
    let file = NamedTempFile::new().unwrap();
    let content = b"Lorem ipsum dolor sit amet";

    fs::write(file.path(), content).unwrap();

    let hash = hash_file_block(file.path(), (content.len() / 2) as u64).unwrap();

    assert_eq!(hash, blake3::hash(&content[0..(content.len() / 2)]));
  }

  #[test]
  fn test_size_collect_empty_path() {
    let paths = collect_by_size(vec![]);

    assert_eq!(paths.len(), 0);
  }

  #[test]
  fn test_size_collect_some_valid_paths() {
    let files: Vec<_> = (0..2).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();

        fs::write(file.path(), vec![b'A'; 1]).unwrap();

        return file;
      })
      .collect();
    let mut fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();

    // Invalid path doesn't ruin search
    let mut paths = collect_by_size(vec![PathBuf::from("/foo-bar-baz")].into_iter().chain(fpaths.clone()).collect());

    fpaths.sort();
    paths[0].1.sort();

    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].0, 1);
    assert_eq!(paths[0].1, fpaths);
  }

  #[test]
  fn test_size_collect_empty_sizes_are_removed() {
    let files: Vec<_> = (0..2).into_iter()
      .map(|_| NamedTempFile::new().unwrap())
      .collect();
    let fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();

    let paths = collect_by_size(fpaths);

    assert_eq!(paths.len(), 0);
  }

  #[test]
  fn test_size_collect_unique_sizes_are_removed() {
    let file_1 = NamedTempFile::new().unwrap();
    let file_2 = NamedTempFile::new().unwrap();
    let path_1 = file_1.path().to_path_buf();
    let path_2 = file_2.path().to_path_buf();

    // One file that matches
    fs::write(file_1.path(), vec![b'A'; 1]).unwrap();
    fs::write(file_2.path(), vec![b'A'; 1]).unwrap();

    let mut dupes = vec![path_1, path_2];

    dupes.sort();

    let files: Vec<_> = (2..50).into_iter()
      .map(|n| {
        let file = NamedTempFile::new().unwrap();

        fs::write(file.path(), vec![b'A'; n]).unwrap();

        return file;
      })
      .chain([file_1, file_2])
      .collect();
    let fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();

    let mut paths = collect_by_size(fpaths);

    paths[0].1.sort();

    // Two files match, both 1 identical size
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].0, 1);
    assert_eq!(paths[0].1, dupes);
  }

  #[test]
  fn test_hash_collect_invalid_path() {
    let files: Vec<_> = (0..2).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();
        let content = vec![b'A'; 1];

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let mut fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    // This essentially tests if a file was found, but somehow disappeared
    // before it got to this function.
    let mut paths = collect_by_hash_n(vec![(1, vec![PathBuf::from("/foo-bar-baz")].into_iter().chain(fpaths.clone()).collect())], 4_096);

    fpaths.sort();
    paths[0].1.sort();

    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].0, 1);
    assert_eq!(paths[0].1, fpaths);
  }

  #[test]
  fn test_hash_collect_empty_path() {
    let file = NamedTempFile::new().unwrap();
    let paths = collect_by_hash_n(vec![(0, vec![file.path().to_path_buf()])], 4_096);

    assert_eq!(paths.len(), 0);
  }

  #[test]
  fn test_find_different_before_4_096() {
    let files: Vec<_> = (1..3).into_iter()
      .map(|n| {
        let file = NamedTempFile::new().unwrap();
        let content = vec![if n % 2 == 0 { b'A' } else { b'B' }; 1];

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let paths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let paths = find(paths);

    assert_eq!(paths.len(), 0);
  }

  #[test]
  fn test_find_different_after_4_096() {
    let files: Vec<_> = (1..3).into_iter()
      .map(|n| {
        let file = NamedTempFile::new().unwrap();
        let content: Vec<_> = vec![b'A'; 4_096].into_iter()
          .chain(vec![if n % 2 == 0 { b'A' } else { b'B' }; 1])
          .collect();

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let paths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let paths = find(paths);

    assert_eq!(paths.len(), 0);
  }

  #[test]
  fn test_find_identical_before_4_096() {
    let files: Vec<_> = (1..3).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();
        let content = vec![b'A'; 1];

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let mut fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let paths = find(fpaths.clone());

    fpaths.sort();

    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0], fpaths);
  }

  #[test]
  fn test_find_identical_after_4_096() {
    let files: Vec<_> = (1..3).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();
        let content: Vec<_> = vec![b'A'; 4_096].into_iter()
          .chain(vec![b'A'; 1])
          .collect();

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let mut fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let paths = find(fpaths.clone());

    fpaths.sort();

    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0], fpaths);
  }

  #[test]
  fn test_find_same_sizes_different_contents_are_separated() {
    let files_a: Vec<_> = (1..3).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();
        let content = vec![b'A'; 1];

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let files_b: Vec<_> = (1..3).into_iter()
      .map(|_| {
        let file = NamedTempFile::new().unwrap();
        let content = vec![b'B'; 1];

        fs::write(file.path(), content).unwrap();

        return file;
      })
      .collect();
    let mut paths_a: Vec<_> = files_a.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let mut paths_b: Vec<_> = files_b.iter()
      .map(|file| file.path().to_path_buf())
      .collect();

    paths_a.sort();
    paths_b.sort();

    let files: Vec<_> = std::iter::chain(files_a, files_b).collect();
    let fpaths: Vec<_> = files.iter()
      .map(|file| file.path().to_path_buf())
      .collect();
    let paths = find(fpaths);
    let mut found_paths = vec![paths_a, paths_b];

    found_paths.sort();

    assert_eq!(paths, found_paths);
  }
}