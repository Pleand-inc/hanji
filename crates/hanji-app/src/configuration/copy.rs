use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use hanji_configuration::loading::ReadFiles;
use hanji_lisp::Language;
use hanji_protocol::relay::RelayHost;
use hanji_system::files::make_folder;
use hanji_system::places::folder_of_hanji_in;

use crate::configuration::folder::Folder;
use crate::configuration::whole_files::write_whole;

const NAME_OF_THE_COPY: &str = "configuration";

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

impl KeptCopy {
    #[must_use]
    pub fn in_the_home(home: &Path) -> Self {
        Self::beside_the_records_in(&folder_of_hanji_in(home))
    }

    #[must_use]
    pub fn beside_the_records_in(folder_of_the_holder: &Path) -> Self {
        Self {
            folder: folder_of_the_holder.join(NAME_OF_THE_COPY),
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
        make_folder(&new)?;
        for (name, bytes) in files {
            let path = new.join(name);
            if let Some(folder) = path.parent() {
                make_folder(folder)?;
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

    fn file_of_the_relay(&self) -> PathBuf {
        self.folder.with_added_extension("relay")
    }

    pub fn keep_the_relay(&self, relay: Option<&RelayHost>) -> io::Result<()> {
        let file = self.file_of_the_relay();
        if let Some(folder) = file.parent() {
            make_folder(folder)?;
        }
        write_whole(&file, relay.map_or("", RelayHost::as_written))
    }

    pub fn relay(&self) -> io::Result<Option<RelayHost>> {
        match fs::read_to_string(self.file_of_the_relay()) {
            Ok(name) => Ok(RelayHost::named_by(&name)),
            Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
            Err(cause) => Err(cause),
        }
    }

    #[must_use]
    pub fn read(&self, language: &Language) -> Option<ReadFiles> {
        [self.folder.clone(), self.of_the_time_before()]
            .into_iter()
            .find_map(|root| Folder { root }.read(language))
    }
}
