use std::env;
use std::path::{Path, PathBuf};

fn told_by_windows(variable: &str, home: &Path) -> Option<PathBuf> {
    if env::home_dir().as_deref() != Some(home) {
        return None;
    }
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
}

#[must_use]
pub fn installed_hanji_in(home: &Path) -> PathBuf {
    told_by_windows("LOCALAPPDATA", home)
        .unwrap_or_else(|| home.join(r"AppData\Local"))
        .join(r"Programs\hanji")
}

#[must_use]
pub fn curl_of_the_system() -> PathBuf {
    env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join(r"System32\curl.exe")
}

#[must_use]
pub fn folder_of_hanji_in(home: &Path) -> PathBuf {
    told_by_windows("LOCALAPPDATA", home)
        .unwrap_or_else(|| home.join(r"AppData\Local"))
        .join("hanji")
}

#[must_use]
pub fn logs_of_hanji_in(home: &Path) -> PathBuf {
    folder_of_hanji_in(home).join("logs")
}

#[must_use]
pub fn configuration_of_hanji_in(home: &Path) -> PathBuf {
    told_by_windows("APPDATA", home)
        .unwrap_or_else(|| home.join(r"AppData\Roaming"))
        .join("hanji")
}
