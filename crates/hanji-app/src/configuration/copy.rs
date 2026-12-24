use std::fs::{self, DirBuilder};
use std::io::{self, ErrorKind};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use hanji_lisp::Language;

use crate::configuration::folder::Folder;
use crate::configuration::loading::ReadFiles;

const FOLDER_IN_THE_HOME: &str = "Library/Application Support/hanji/configuration";
const FOR_THE_USER_ALONE: u32 = 0o700;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct KeptCopy {
    pub folder: PathBuf,
}

fn unless_missing(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(()),
        Ok(()) | Err(_) => done,
    }
}

fn make_the_folder(path: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(FOR_THE_USER_ALONE)
        .create(path)
}

impl KeptCopy {
    #[must_use]
    pub fn in_the_home(home: &Path) -> Self {
        Self {
            folder: home.join(FOLDER_IN_THE_HOME),
        }
    }

    fn before_it_is_whole(&self) -> PathBuf {
        self.folder.with_added_extension("new")
    }

    fn of_the_time_before(&self) -> PathBuf {
        self.folder.with_added_extension("old")
    }

    pub fn keep(&self, files: &[(String, Vec<u8>)]) -> io::Result<()> {
        let new = self.before_it_is_whole();
        let old = self.of_the_time_before();
        unless_missing(fs::remove_dir_all(&new))?;
        make_the_folder(&new)?;
        for (name, bytes) in files {
            let path = new.join(name);
            if let Some(folder) = path.parent() {
                make_the_folder(folder)?;
            }
            fs::write(path, bytes)?;
        }
        if self.folder.exists() {
            unless_missing(fs::remove_dir_all(&old))?;
            fs::rename(&self.folder, &old)?;
        }
        fs::rename(&new, &self.folder)?;
        unless_missing(fs::remove_dir_all(&old))
    }

    #[must_use]
    pub fn read(&self, language: &Language) -> Option<ReadFiles> {
        [self.folder.clone(), self.of_the_time_before()]
            .into_iter()
            .find_map(|root| Folder { root }.read(language))
    }
}
