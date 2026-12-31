use std::fs::{self, DirBuilder, File, Metadata, OpenOptions, Permissions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rustix::fs::{Access, CWD, RenameFlags, access, renameat_with};

use super::user::User;
use crate::{Failure, FolderFailure};

const FOLDER_OF_ITS_USER: u32 = 0o700;
const FILE_OF_ITS_USER: u32 = 0o600;
const EVERY_RIGHT: u32 = 0o7777;

pub fn make_folder(path: &Path) -> Result<(), Failure> {
    DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_OF_ITS_USER)
        .create(path)
        .map_err(Failure::from)
}

fn made(folder: &Path) -> Result<(), FolderFailure> {
    make_folder(folder).map_err(|failure| FolderFailure::Refused(failure.into()))
}

pub fn keep_folder_for(user: &User, folder: &Path) -> Result<(), FolderFailure> {
    let found = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return made(folder),
        Err(cause) => return Err(FolderFailure::Refused(cause)),
    };
    if found.is_symlink() || !user.is_numbered(found.uid()) {
        return Err(FolderFailure::NotOwned);
    }
    if !found.is_dir() {
        return Err(FolderFailure::NotAFolder);
    }
    fs::set_permissions(folder, Permissions::from_mode(FOLDER_OF_ITS_USER))
        .map_err(FolderFailure::Refused)
}

fn is_for_its_user_alone(found: &Metadata) -> bool {
    found.permissions().mode() & EVERY_RIGHT == FILE_OF_ITS_USER
}

fn opened_for_its_user(options: &mut OpenOptions, path: &Path) -> Result<File, Failure> {
    let file = options.create(true).mode(FILE_OF_ITS_USER).open(path)?;
    if !is_for_its_user_alone(&file.metadata()?) {
        file.set_permissions(Permissions::from_mode(FILE_OF_ITS_USER))?;
    }
    Ok(file)
}

pub fn emptied_for_its_user(path: &Path) -> Result<File, Failure> {
    opened_for_its_user(OpenOptions::new().write(true).truncate(true), path)
}

pub fn continued_for_its_user(path: &Path) -> Result<File, Failure> {
    opened_for_its_user(OpenOptions::new().append(true), path)
}

pub fn close_file_to_others(path: &Path) -> Result<(), Failure> {
    if !is_for_its_user_alone(&fs::metadata(path)?) {
        fs::set_permissions(path, Permissions::from_mode(FILE_OF_ITS_USER))?;
    }
    Ok(())
}

pub fn synchronise(path: &Path) -> Result<(), Failure> {
    File::open(path)?.sync_all().map_err(Failure::from)
}

pub fn exchange(one: &Path, other: &Path) -> io::Result<()> {
    renameat_with(CWD, one, CWD, other, RenameFlags::EXCHANGE).map_err(io::Error::from)
}

#[must_use]
pub fn may_be_run(path: &Path) -> bool {
    path.is_file() && access(path, Access::EXEC_OK).is_ok()
}

#[must_use]
pub fn changed_after(path: &Path, time: SystemTime) -> bool {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let limit = (
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        i64::from(since.subsec_nanos()),
    );
    fs::symlink_metadata(path)
        .is_ok_and(|metadata| (metadata.ctime(), metadata.ctime_nsec()) > limit)
}
