use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use hanji_system::files::{close_file_to_others, continued_for_its_user, make_folder};
use hanji_system::places::logs_of_hanji_in;

use crate::configuration::utc::text_of;

const FOLDER_OF_THE_LOGS: &str = "logs";
const NAME_OF_THE_LOG: &str = "configuration.log";
const MOST_BYTES_OF_A_FILE: u64 = 1024 * 1024;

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
            path: logs_of_hanji_in(home).join(NAME_OF_THE_LOG),
        }
    }

    #[must_use]
    pub fn beside_the_records_in(folder_of_the_holder: &Path) -> Self {
        Self {
            path: folder_of_the_holder
                .join(FOLDER_OF_THE_LOGS)
                .join(NAME_OF_THE_LOG),
        }
    }

    pub fn write(&self, time: SystemTime, text: &str) -> io::Result<()> {
        let line = format!("{} {}\n", text_of(time), on_one_line(text));
        if let Some(folder) = self.path.parent() {
            make_folder(folder)?;
        }
        let length = self.length_of_what_is_there()?;
        let added = u64::try_from(line.len()).unwrap_or(u64::MAX);
        if length > 0 && length.saturating_add(added) > MOST_BYTES_OF_A_FILE {
            fs::rename(&self.path, self.path.with_added_extension("1"))?;
        }
        continued_for_its_user(&self.path)?.write_all(line.as_bytes())
    }

    fn length_of_what_is_there(&self) -> io::Result<u64> {
        let metadata = match fs::metadata(&self.path) {
            Ok(metadata) => metadata,
            Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(0),
            Err(cause) => return Err(cause),
        };
        close_file_to_others(&self.path)?;
        Ok(metadata.len())
    }
}
