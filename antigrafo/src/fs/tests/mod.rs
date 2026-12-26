use std::fs;

use indoc::indoc;
use symlink::{symlink_dir, symlink_file};
use tempfile::{NamedTempFile, TempDir, tempdir, tempdir_in};

use super::*;

fn make_temp_tree(paths: &str) -> (TempDir, Vec<PathBuf>) {
  let root = tempdir().unwrap();
  let mut tree: Vec<_> = paths.lines()
    .map(|path| root.path().join(path))
    .collect();

  for path in &tree {
    let parent = path.parent().unwrap();

    fs::create_dir_all(parent).unwrap();
    fs::File::create(path).unwrap();
  }

  // Sort for consistency for `assert_eq!`
  tree.sort();

  // Have to move ownership of `TempDir`, else on drop it gets deleted.
  return (root, tree);
}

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

  assert_eq!(files, [file.path()]);
}

// TODO: use proptest to generate random depth?
#[test]
fn test_traverse_directory_depth() {
  let (dir, tree) = make_temp_tree(indoc! {"
    a.txt
    b/c.txt
    d/e/f.txt
    g/h/i/j.txt
    k/l/m/n/o.txt
    p/q/r/s/t/u.txt
  "});

  let mut files: Vec<_> = traverse(dir.path())
    .collect();

  files.sort();

  assert_eq!(files, tree);
}

#[test]
fn test_traverse_follows_symlink() {
  let dir = tempdir().unwrap();
  let src = NamedTempFile::new_in(&dir).unwrap();
  let dst = dir.path().join("symlink");

  symlink_file(&src, &dst).unwrap();

  let files: Vec<_> = traverse(dir.path())
    .collect();

  // If `WalkDir::follow_links` is not set, symlinks get filtered out.
  assert!(files.contains(&dst));
}

#[test]
fn test_traverse_broken_symlink_is_skipped() {
  let dir = tempdir().unwrap();
  let src = NamedTempFile::new_in(&dir).unwrap();
  let dst = dir.path().join("symlink");

  symlink_file(&src, &dst).unwrap();
  drop(src); // Deletes `src` file, so `dst` is broken

  // Create a new file to test traverse still captures it
  let src = NamedTempFile::new_in(&dir).unwrap();

  let files: Vec<_> = traverse(dir.path())
    .collect();

  assert_eq!(files, [src.path()]);
}

#[test]
fn test_traverse_directory_symlink() {
  let dir = tempdir().unwrap();
  let src = tempdir_in(&dir).unwrap();
  let dst = dir.path().join("symlink-dir");
  let file = NamedTempFile::new_in(&src).unwrap();

  symlink_dir(&src, &dst).unwrap();

  let files: Vec<_> = traverse(dir.path())
    .collect();

  assert_eq!(files.len(), 2);
  // Check that the symlink-dir points to the file
  assert!(files.contains(&dst.join(file.path().file_name().unwrap())));
  // Check that the original directory has the file too
  assert!(files.contains(&file.path().to_path_buf()));
}

#[test]
fn test_collect_nonexistent_path() {
  let files = collect(&[PathBuf::from("/foo-bar-baz")], &None, &None);

  assert_eq!(files.len(), 0);
}

#[test]
fn test_collect_empty_directory() {
  let dir = tempdir().unwrap();
  let files = collect(&[dir.path().to_path_buf()], &None, &None);

  assert_eq!(files.len(), 0);
}

#[test]
fn test_collect_empty_file() {
  let file = NamedTempFile::new().unwrap();
  let files = collect(&[file.path().to_path_buf()], &None, &None);

  assert_eq!(files, [file.path()]);
}

#[test]
fn test_collect_finds_all_files() {
  let (dir, tree) = make_temp_tree(indoc! {"
    a.txt
    b/c.txt
    d/e/f.txt
    g/h/i/j.txt
    k/l/m/n/o.txt
    p/q/r/s/t/u.txt
  "});

  let files = collect(&[dir.path().to_path_buf()], &None, &None);

  assert_eq!(files, tree);
}

#[test]
fn test_collect_multiple_paths_are_all_searched() {
  let (dir1, tree1) = make_temp_tree(indoc! {"
    a.txt
    b.txt
  "});
  let (dir2, tree2) = make_temp_tree(indoc! {"
    c.txt
    d.txt
  "});
  let mut tree = [tree1, tree2].concat();
  let files = collect(&[dir1.path().to_path_buf(), dir2.path().to_path_buf()], &None, &None);

  tree.sort();

  assert_eq!(files, tree);
}

#[test]
fn test_collect_duplicate_paths_are_deduplicated() {
  let (dir, tree) = make_temp_tree(indoc! {"
    a.txt
  "});
  let files = collect(&vec![dir.path().to_path_buf(); 5], &None, &None);

  assert_eq!(files, tree);
}

#[test]
fn test_collect_hard_link_is_deduplicated() {
  let (dir, tree) = make_temp_tree(indoc! {"
    a.txt
  "});

  fs::hard_link(&tree[0], dir.path().join("b.txt")).unwrap();

  let files = collect(&[dir.path().to_path_buf()], &None, &None);

  // Currently, `collect` does not enforce any particular order on which file
  // will be detected. In practice, it seems `b.txt` gets picked up, but there
  // is no specific enforcement of this. As such, the test can only check that
  // the _number_ of files detected deduplicates, but it cannot match any files
  // directly by path.
  //
  // TODO: is this something we want to make defined?
  assert_eq!(files.len(), 1);
}

#[test]
fn test_collect_symlink_is_deduplicated() {
  let (dir, tree) = make_temp_tree(indoc! {"
    a.txt
  "});

  symlink_file(&tree[0], dir.path().join("b.txt")).unwrap();

  let files = collect(&[dir.path().to_path_buf()], &None, &None);

  // see the note on `test_collect_hard_link_is_deduplicated`
  assert_eq!(files.len(), 1);
}

#[test]
fn test_include_regex() {
  let (dir, _) = make_temp_tree(indoc! {"
    a.txt
    b.docx
    c.png
    d.jpg
  "});
  // Include all `*.txt`
  let files: Vec<_> = collect(&[dir.path().to_path_buf()], &Some(Regex::new(r".*\.txt").unwrap()), &None).into_iter()
    .map(|path| path.file_name().unwrap().to_str().unwrap().to_string())
    .collect();

  assert_eq!(files, ["a.txt"]);
}

#[test]
fn test_exclude_regex() {
  let (dir, _) = make_temp_tree(indoc! {"
    a.txt
    b.docx
    c.png
    d.jpg
  "});
  // Exclude all `*.txt`
  let files: Vec<_> = collect(&[dir.path().to_path_buf()], &None, &Some(Regex::new(r".*\.txt").unwrap())).into_iter()
    .map(|path| path.file_name().unwrap().to_str().unwrap().to_string())
    .collect();

  assert_eq!(files, ["b.docx", "c.png", "d.jpg"]);
}

#[test]
fn test_include_exclude_regex() {
  let (dir, _) = make_temp_tree(indoc! {"
    a.txt
    b.docx
    c.png
    d.jpg
  "});
  // Include `*.png` or `*.jpg`, but exclude any file whose name starts with `d`.
  let files: Vec<_> = collect(&[dir.path().to_path_buf()], &Some(Regex::new(r".*\.(png|jpg)").unwrap()), &Some(Regex::new(r"d.*").unwrap())).into_iter()
    .map(|path| path.file_name().unwrap().to_str().unwrap().to_string())
    .collect();

  assert_eq!(files, ["c.png"]);
}