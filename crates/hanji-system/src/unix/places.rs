use std::path::{Path, PathBuf};

#[must_use]
pub fn folder_of_hanji_in(home: &Path) -> PathBuf {
    home.join("Library/Application Support/hanji")
}

#[must_use]
pub fn installed_hanji_in(_home: &Path) -> PathBuf {
    PathBuf::from("/Applications/Hanji.app")
}

#[must_use]
pub fn curl_of_the_system() -> PathBuf {
    PathBuf::from("/usr/bin/curl")
}

#[must_use]
pub fn logs_of_hanji_in(home: &Path) -> PathBuf {
    home.join("Library/Logs/hanji")
}

#[must_use]
pub fn configuration_of_hanji_in(home: &Path) -> PathBuf {
    home.join(".config/hanji")
}
