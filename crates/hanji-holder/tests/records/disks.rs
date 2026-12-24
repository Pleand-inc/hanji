#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hanji_holder::records::{Disk, SystemDisk};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Read,
    Length,
    Write,
    Append,
    Synchronise,
    Rename,
}

pub struct TroubledDisk<F>(pub F);

impl<F: FnMut(Act, &Path) -> io::Result<()>> Disk for TroubledDisk<F> {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        (self.0)(Act::Read, path)?;
        SystemDisk.read(path)
    }

    fn length(&mut self, path: &Path) -> io::Result<Option<u64>> {
        (self.0)(Act::Length, path)?;
        SystemDisk.length(path)
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        (self.0)(Act::Write, path)?;
        SystemDisk.write(path, bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        (self.0)(Act::Append, path)?;
        SystemDisk.append(path, bytes)
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        (self.0)(Act::Synchronise, path)?;
        SystemDisk.synchronise(path)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        (self.0)(Act::Rename, from)?;
        SystemDisk.rename(from, to)
    }
}

pub struct DiskThatLosesItsPower {
    folder: PathBuf,
    after_the_loss: PathBuf,
    synchronised: BTreeMap<PathBuf, Vec<u8>>,
}

impl DiskThatLosesItsPower {
    pub fn new(folder: &Path, after_the_loss: &Path) -> Self {
        Self {
            folder: folder.to_path_buf(),
            after_the_loss: after_the_loss.to_path_buf(),
            synchronised: BTreeMap::new(),
        }
    }

    fn place_after_the_loss(&self, path: &Path) -> PathBuf {
        self.after_the_loss
            .join(path.strip_prefix(&self.folder).unwrap())
    }

    fn keep_the_names_of(&self, folder: &Path) {
        let kept = self.place_after_the_loss(folder);
        fs::create_dir_all(&kept).unwrap();
        for entry in fs::read_dir(&kept).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::remove_file(entry.path()).unwrap();
            }
        }
        for entry in fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                let bytes = self.synchronised.get(&entry.path());
                fs::write(
                    kept.join(entry.file_name()),
                    bytes.map_or(&[][..], Vec::as_slice),
                )
                .unwrap();
            }
        }
    }
}

impl Disk for DiskThatLosesItsPower {
    fn read(&mut self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        SystemDisk.read(path)
    }

    fn length(&mut self, path: &Path) -> io::Result<Option<u64>> {
        SystemDisk.length(path)
    }

    fn write(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.synchronised.remove(path);
        SystemDisk.write(path, bytes)
    }

    fn append(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        SystemDisk.append(path, bytes)
    }

    fn synchronise(&mut self, path: &Path) -> io::Result<()> {
        SystemDisk.synchronise(path)?;
        if path.is_dir() {
            self.keep_the_names_of(path);
        } else {
            self.synchronised
                .insert(path.to_path_buf(), fs::read(path)?);
        }
        Ok(())
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.rename(from, to)?;
        self.synchronised.remove(to);
        if let Some(bytes) = self.synchronised.remove(from) {
            self.synchronised.insert(to.to_path_buf(), bytes);
        }
        Ok(())
    }
}
