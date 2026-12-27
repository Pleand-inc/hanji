use std::path::{Path, PathBuf};

#[must_use]
pub fn folder_of_hanji_in(home: &Path) -> PathBuf {
    home.join("Library/Application Support/hanji")
}

#[must_use]
pub fn logs_of_hanji_in(home: &Path) -> PathBuf {
    home.join("Library/Logs/hanji")
}

#[must_use]
pub fn configuration_of_hanji_in(home: &Path) -> PathBuf {
    home.join(".config/hanji")
}
