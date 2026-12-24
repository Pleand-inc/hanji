use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

const FOLDER_OF_ITS_USER: u32 = 0o700;
const FILE_OF_ITS_USER: u32 = 0o600;
const EVERY_RIGHT: u32 = 0o7777;

pub trait Disk {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>>;
    fn length(&mut self, path: &Path) -> io::Result<Option<u64>>;
    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn synchronise(&mut self, path: &Path) -> io::Result<()>;
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SystemDisk;

impl Disk for SystemDisk {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        none_when_absent(fs::read(path))
    }

    fn length(&mut self, path: &Path) -> io::Result<Option<u64>> {
        none_when_absent(fs::symlink_metadata(path).map(|facts| facts.len()))
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        make_the_folder_of(path)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(FILE_OF_ITS_USER)
            .open(path)?;
        keep_for_its_user(&file)?;
        file.write_all(bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        make_the_folder_of(path)?;
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(FILE_OF_ITS_USER)
            .open(path)?;
        keep_for_its_user(&file)?;
        let length_before = file.metadata()?.len();
        match file.write_all(bytes) {
            Ok(()) => Ok(()),
            Err(cause) => file.set_len(length_before).and(Err(cause)),
        }
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        File::open(path)?.sync_all()
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

pub(crate) fn make_folder(path: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_OF_ITS_USER)
        .create(path)
}

pub(crate) fn close_folder_to_others(path: &Path) -> io::Result<()> {
    fs::set_permissions(path, Permissions::from_mode(FOLDER_OF_ITS_USER))
}

pub(crate) fn none_when_absent<T>(found: io::Result<T>) -> io::Result<Option<T>> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(cause),
    }
}

fn make_the_folder_of(path: &Path) -> io::Result<()> {
    path.parent().map_or(Ok(()), make_folder)
}

fn keep_for_its_user(file: &File) -> io::Result<()> {
    let mode = file.metadata()?.permissions().mode() & EVERY_RIGHT;
    if mode == FILE_OF_ITS_USER {
        return Ok(());
    }
    file.set_permissions(Permissions::from_mode(FILE_OF_ITS_USER))
}
