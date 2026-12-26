use std::path::PathBuf;

pub mod exact;

pub struct DuplicateGroup {
  paths: Vec<PathBuf>,
}

impl DuplicateGroup {
  pub fn paths(&self) -> &[PathBuf] {
    return &self.paths;
  }
}