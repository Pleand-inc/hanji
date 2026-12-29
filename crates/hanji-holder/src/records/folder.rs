use std::path::{Path, PathBuf};

#[must_use]
pub fn trust_folder_in(folder: &Path) -> PathBuf {
    folder.join("trust")
}
