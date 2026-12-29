use std::env;
use std::path::{Component, Path, PathBuf, Prefix};

const DRIVES_IN_A_DISTRIBUTION: &str = "/mnt";

fn told_by_windows(variable: &str, home: &Path) -> Option<PathBuf> {
    if env::home_dir().as_deref() != Some(home) {
        return None;
    }
    env::var_os(variable)
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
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

#[must_use]
pub fn as_a_distribution_names(path: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return None;
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
        return None;
    };
    if parts.next() != Some(Component::RootDir) {
        return None;
    }
    let letter = char::from(letter.to_ascii_lowercase());
    let drive = format!("{DRIVES_IN_A_DISTRIBUTION}/{letter}");
    parts
        .try_fold(drive, |named, part| {
            Some(format!("{named}/{}", part.as_os_str().to_str()?))
        })
        .map(PathBuf::from)
}
