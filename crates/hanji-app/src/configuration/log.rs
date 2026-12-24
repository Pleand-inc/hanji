use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::configuration::utc::text_of;

const FILE_IN_THE_HOME: &str = "Library/Logs/hanji/configuration.log";
const MOST_BYTES_OF_A_FILE: u64 = 1024 * 1024;
const FOR_THE_USER_ALONE: u32 = 0o600;
const FOLDER_FOR_THE_USER_ALONE: u32 = 0o700;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ConfigurationLog {
    pub path: PathBuf,
}

fn on_one_line(text: &str) -> String {
    let mut line = String::new();
    for letter in text.replace("\r\n", "\n").chars() {
        if letter.is_control() {
            line.extend(letter.escape_default());
        } else {
            line.push(letter);
        }
    }
    line
}

impl ConfigurationLog {
    #[must_use]
    pub fn in_the_home(home: &Path) -> Self {
        Self {
            path: home.join(FILE_IN_THE_HOME),
        }
    }

    pub fn write(&self, time: SystemTime, text: &str) -> io::Result<()> {
        let line = format!("{} {}\n", text_of(time), on_one_line(text));
        if let Some(folder) = self.path.parent() {
            DirBuilder::new()
                .recursive(true)
                .mode(FOLDER_FOR_THE_USER_ALONE)
                .create(folder)?;
        }
        let length = self.length_of_what_is_there()?;
        let added = u64::try_from(line.len()).unwrap_or(u64::MAX);
        if length > 0 && length.saturating_add(added) > MOST_BYTES_OF_A_FILE {
            fs::rename(&self.path, self.path.with_added_extension("1"))?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .mode(FOR_THE_USER_ALONE)
            .open(&self.path)?
            .write_all(line.as_bytes())
    }

    fn length_of_what_is_there(&self) -> io::Result<u64> {
        let metadata = match fs::metadata(&self.path) {
            Ok(metadata) => metadata,
            Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(0),
            Err(cause) => return Err(cause),
        };
        if metadata.permissions().mode() & 0o777 != FOR_THE_USER_ALONE {
            fs::set_permissions(&self.path, Permissions::from_mode(FOR_THE_USER_ALONE))?;
        }
        Ok(metadata.len())
    }
}
