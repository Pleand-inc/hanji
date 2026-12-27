#![cfg(test)]

use std::env;
use std::fs;
#[cfg(unix)]
use std::fs::Permissions;
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process;

pub struct Room(PathBuf);

impl Room {
    pub fn for_the_test(name: &str) -> Self {
        let path = env::temp_dir().join(format!("hs-{}-{name}", process::id()));
        if let Err(cause) = fs::remove_dir_all(&path) {
            assert_eq!(cause.kind(), ErrorKind::NotFound);
        }
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        if let Err(cause) = fs::remove_dir_all(&self.0) {
            eprintln!("{} was left: {cause}", self.0.display());
        }
    }
}

#[cfg(unix)]
pub fn mode_of(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}

#[cfg(unix)]
pub fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}
