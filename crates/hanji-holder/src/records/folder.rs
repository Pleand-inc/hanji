use std::fmt;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use crate::records::disk::{close_folder_to_others, make_folder, none_when_absent};

#[derive(Debug)]
pub enum FolderFailure {
    NotOwned,
    NotAFolder,
    Refused(io::Error),
}

impl fmt::Display for FolderFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOwned => formatter.write_str("folder-not-owned"),
            Self::NotAFolder => formatter.write_str("no folder is at the place of the folder"),
            Self::Refused(cause) => write!(formatter, "the folder was refused: {cause}"),
        }
    }
}

#[must_use]
pub fn folder_in(home: &Path) -> PathBuf {
    home.join("Library/Application Support/hanji")
}

#[must_use]
pub fn trust_folder_in(folder: &Path) -> PathBuf {
    folder.join("trust")
}

pub fn keep_folder_for(user: u32, folder: &Path) -> Result<(), FolderFailure> {
    let found = none_when_absent(fs::symlink_metadata(folder)).map_err(FolderFailure::Refused)?;
    let Some(found) = found else {
        return make_folder(folder).map_err(FolderFailure::Refused);
    };
    if found.is_symlink() || found.uid() != user {
        return Err(FolderFailure::NotOwned);
    }
    if !found.is_dir() {
        return Err(FolderFailure::NotAFolder);
    }
    close_folder_to_others(folder).map_err(FolderFailure::Refused)
}
