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
  assert_eq!(paths[0].paths(), fpaths);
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
  assert_eq!(paths[0].paths(), fpaths);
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
  let paths: Vec<_> = find(fpaths).into_iter()
    .map(|group| group.paths)
    .collect();
  let mut found_paths = vec![paths_a, paths_b];

  found_paths.sort();

  assert_eq!(paths, found_paths);
}