use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use hanji_system::files;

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
        files::emptied_for_its_user(path)?.write_all(bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        make_the_folder_of(path)?;
        let mut file = files::continued_for_its_user(path)?;
        let length_before = file.metadata()?.len();
        match file.write_all(bytes) {
            Ok(()) => Ok(()),
            Err(cause) => file.set_len(length_before).and(Err(cause)),
        }
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        files::synchronise(path).map_err(io::Error::from)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

pub(crate) fn none_when_absent<T>(found: io::Result<T>) -> io::Result<Option<T>> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(cause),
    }
}

fn make_the_folder_of(path: &Path) -> io::Result<()> {
    path.parent()
        .map_or(Ok(()), files::make_folder)
        .map_err(io::Error::from)
}
