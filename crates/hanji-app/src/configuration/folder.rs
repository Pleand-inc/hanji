use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

use hanji_lisp::{Content, Language, MOST_BYTES_IN_A_FILE};

use crate::configuration::loading::{FIRST_FILE, ReadFiles};

const FOLDER_IN_THE_HOME: &str = ".config/hanji";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Folder {
    pub root: PathBuf,
}

fn is_missing(cause: &io::Error) -> bool {
    [ErrorKind::NotFound, ErrorKind::NotADirectory].contains(&cause.kind())
}

fn bytes_of(path: &Path) -> io::Result<Content> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Ok(Content::NotRead("it is no file".to_owned()));
    }
    let most = u64::try_from(MOST_BYTES_IN_A_FILE).unwrap_or(u64::MAX);
    if metadata.len() > most {
        return Ok(Content::TooLarge);
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(most.saturating_add(1))
        .read_to_end(&mut bytes)?;
    Ok(if bytes.len() > MOST_BYTES_IN_A_FILE {
        Content::TooLarge
    } else {
        Content::Bytes(bytes)
    })
}

impl Folder {
    #[must_use]
    pub fn of_the_user(home: &Path) -> Self {
        Self {
            root: home.join(FOLDER_IN_THE_HOME),
        }
    }

    #[must_use]
    pub fn path_of(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }

    #[must_use]
    pub fn content_of(&self, file: &str) -> Content {
        bytes_of(&self.path_of(file)).unwrap_or_else(|cause| {
            if is_missing(&cause) {
                Content::Missing
            } else {
                Content::NotRead(cause.to_string())
            }
        })
    }

    #[must_use]
    pub fn has_a_configuration(&self) -> bool {
        fs::symlink_metadata(self.path_of(FIRST_FILE))
            .map_or_else(|cause| !is_missing(&cause), |_| true)
    }

    #[must_use]
    pub fn read(&self, language: &Language) -> Option<ReadFiles> {
        self.has_a_configuration()
            .then(|| ReadFiles::read(language, |file| self.content_of(file)))
    }
}
