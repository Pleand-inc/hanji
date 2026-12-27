use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;
use std::time::SystemTime;

use super::command::{endings_of_programs, ends_with_one_of};
use super::rights;
use super::user::User;
use crate::{Failure, FolderFailure};

fn make_one_folder(path: &Path) -> Result<(), Failure> {
    match fs::create_dir(path) {
        Err(cause) if cause.kind() == ErrorKind::AlreadyExists && path.is_dir() => Ok(()),
        Err(cause) => Err(cause.into()),
        Ok(()) => rights::give_the_folder_to(&User::of_this_program(), path).map_err(Failure::from),
    }
}

pub fn make_folder(path: &Path) -> Result<(), Failure> {
    if path.as_os_str().is_empty() || path.is_dir() {
        return Ok(());
    }
    if let Some(above) = path.parent() {
        make_folder(above)?;
    }
    make_one_folder(path)
}

pub fn keep_folder_for(user: &User, folder: &Path) -> Result<(), FolderFailure> {
    let found = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            return make_folder(folder).map_err(|failure| FolderFailure::Refused(failure.into()));
        }
        Err(cause) => return Err(FolderFailure::Refused(cause)),
    };
    let is_of_the_user =
        rights::is_of_the_user_or_the_system(user, folder).map_err(FolderFailure::Refused)?;
    if found.is_symlink() || !is_of_the_user {
        return Err(FolderFailure::NotOwned);
    }
    if !found.is_dir() {
        return Err(FolderFailure::NotAFolder);
    }
    rights::give_the_folder_to(user, folder).map_err(FolderFailure::Refused)
}

fn opened_for_its_user(options: &mut OpenOptions, path: &Path) -> Result<File, Failure> {
    let file = options.create(true).open(path)?;
    close_file_to_others(path)?;
    Ok(file)
}

pub fn emptied_for_its_user(path: &Path) -> Result<File, Failure> {
    opened_for_its_user(OpenOptions::new().write(true).truncate(true), path)
}

pub fn continued_for_its_user(path: &Path) -> Result<File, Failure> {
    opened_for_its_user(OpenOptions::new().append(true), path)
}

pub fn close_file_to_others(path: &Path) -> Result<(), Failure> {
    rights::give_the_file_to(&User::of_this_program(), path).map_err(Failure::from)
}

pub fn synchronise(path: &Path) -> Result<(), Failure> {
    if path.is_dir() {
        return Ok(());
    }
    let file = OpenOptions::new().write(true).open(path)?;
    file.sync_all().map_err(Failure::from)
}

#[must_use]
pub fn may_be_run(path: &Path) -> bool {
    path.is_file() && ends_with_one_of(&endings_of_programs(env::var_os("PATHEXT")), path)
}

#[must_use]
pub fn changed_after(path: &Path, time: SystemTime) -> bool {
    fs::symlink_metadata(path)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|modified| modified > time)
}
