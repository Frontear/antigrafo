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

pub fn collect(paths: Vec<PathBuf>) -> Vec<DirEntry> {
  log::trace!("Collecting the following paths:");
  for path in paths.iter() {
    log::trace!("  - {}", path.display());
  }

  return paths
    .into_iter()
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
mod tests {
  use std::fs;
  use std::io::Write;

  use proptest::{collection, prelude::*};
  use tempfile::{NamedTempFile, tempdir};

  use super::*;

  const PATH_REGEX: &str = r"[0-9A-Za-z]{1,10}";

  #[test]
  fn test_traverse_nonexistent_path() {
    let files = traverse(PathBuf::from("/foo-bar-baz"));

    assert_eq!(files.count(), 0);
  }

  #[test]
  fn test_traverse_empty_directory() {
    let dir = tempdir().unwrap();
    let files: Vec<_> = traverse(&dir)
      .collect();

    assert_eq!(files.len(), 0);
  }

  #[test]
  fn test_traverse_empty_file() {
    let file = NamedTempFile::new().unwrap();
    let files: Vec<_> = traverse(&file)
      .collect();

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path(), file.path());
  }

  proptest! {
    #[test]
    fn test_traverse_non_empty_directory(
      paths in collection::hash_set(PATH_REGEX, 1..4),
    ) {
      let dir = tempdir().unwrap();
      for path in paths.iter() {
        fs::File::create_new(dir.path().join(path))
          .unwrap();
      }
      let files: Vec<_> = traverse(&dir)
        .collect();

      assert_eq!(files.len(), paths.len());
      // `traverse` does not guarantee order
      for file in files.iter() {
        let name = file.path()
          .file_name()
          .unwrap()
          .to_str()
          .unwrap();

        assert!(paths.contains(&name.to_string()));
      }
    }

    #[test]
    fn test_traverse_non_empty_file(
      content in r"\S{10,100}",
    ) {
      let mut file = NamedTempFile::new().unwrap();
      writeln!(file, "{}", content).unwrap();

      let files: Vec<_> = traverse(&file)
        .collect();

      assert_eq!(files.len(), 1);
      assert_eq!(files[0].path(), file.path());
    }
  }
}