use std::fmt;
use std::io;
use std::path::{self, Path, PathBuf};

use hanji_holder::serving::socket_for_viewers_in;
use hanji_system::places::folder_of_hanji_in;
use hanji_system::start_apart;

const NAME_OF_THE_PROGRAM: &str = "hanji-holder.exe";
const FOLDER: &str = "--folder";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Installation {
    pub folder: PathBuf,
    pub folder_of_the_programs: PathBuf,
}

#[derive(Debug)]
pub enum Failure {
    ProgramMissing,
    NoPlace(io::Error),
    NotStarted(hanji_system::Failure),
    HolderIsNotReplaced,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramMissing => formatter.write_str("the program of the holder is missing"),
            Self::NoPlace(cause) => write!(formatter, "the folder has no whole path: {cause}"),
            Self::NotStarted(cause) => write!(formatter, "the holder was not started: {cause}"),
            Self::HolderIsNotReplaced => {
                formatter.write_str("the app replaces no running holder on Windows")
            }
        }
    }
}

#[must_use]
pub fn quoted_for_the_shell(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

impl Installation {
    #[must_use]
    pub fn in_the_home(home: &Path, programs: PathBuf) -> Self {
        Self::in_a_folder(folder_of_hanji_in(home), programs)
    }

    #[must_use]
    pub fn in_a_folder(folder: PathBuf, programs: PathBuf) -> Self {
        Self {
            folder,
            folder_of_the_programs: programs,
        }
    }

    #[must_use]
    pub fn socket(&self) -> PathBuf {
        socket_for_viewers_in(&self.folder)
    }

    fn program(&self) -> PathBuf {
        self.folder_of_the_programs.join(NAME_OF_THE_PROGRAM)
    }

    #[must_use]
    pub fn has_its_program(&self) -> bool {
        self.program().is_file()
    }

    pub fn start_the_holder(&self) -> Result<(), Failure> {
        if !self.has_its_program() {
            return Err(Failure::ProgramMissing);
        }
        let folder = path::absolute(&self.folder).map_err(Failure::NoPlace)?;
        start_apart(&self.program(), &[FOLDER.as_ref(), folder.as_ref()])
            .map_err(Failure::NotStarted)
    }

    pub fn lay_the_new_version_ready(&self) -> Result<(), Failure> {
        Err(Failure::HolderIsNotReplaced)
    }
}
