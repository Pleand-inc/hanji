use std::fmt::{self, Display, Formatter};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

use hanji_configuration::chosen_options::ChosenOptions;
use hanji_configuration::lines::files::FILE_OF_THE_LINES;
use hanji_configuration::loading::{FILE_OF_THE_SETTINGS, FIRST_FILE, ReadFiles};
use hanji_configuration::request::NotKept;
use hanji_lisp::{Content, Data, Language, MOST_BYTES_IN_A_FILE};
use hanji_system::places::configuration_of_hanji_in;

use crate::configuration::guide::{
    FILE_OF_THE_GUIDE, FILE_THAT_POINTS_TO_THE_GUIDE, POINTS_TO_THE_GUIDE, guide_naming,
    is_a_guide_that_hanji_wrote,
};
use crate::configuration::whole_files::write_whole;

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

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NoFolder {
    IsMissing(PathBuf),
}

impl Display for NoFolder {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::IsMissing(root) => write!(out, "the folder {} does not exist", root.display()),
        }
    }
}

impl Folder {
    #[must_use]
    pub fn of_the_user(home: &Path) -> Self {
        Self {
            root: configuration_of_hanji_in(home),
        }
    }

    pub fn given_or_of_the_user(given: Option<&String>, home: &Path) -> Result<Self, NoFolder> {
        let Some(root) = given.map(PathBuf::from) else {
            return Ok(Self::of_the_user(home));
        };
        if root.is_dir() {
            Ok(Self { root })
        } else {
            Err(NoFolder::IsMissing(root))
        }
    }

    #[must_use]
    pub fn told_without_a_configuration(&self) -> String {
        format!(
            "{} holds no {FIRST_FILE}, no {FILE_OF_THE_SETTINGS} and no {FILE_OF_THE_LINES}, so \
             the default configuration is used",
            self.root.display()
        )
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
    pub fn holds(&self, file: &str) -> bool {
        fs::symlink_metadata(self.path_of(file)).map_or_else(|cause| !is_missing(&cause), |_| true)
    }

    fn chosen_options(&self) -> Option<ChosenOptions> {
        match self.content_of(FILE_OF_THE_SETTINGS) {
            Content::Bytes(bytes) => ChosenOptions::read(str::from_utf8(&bytes).ok()?),
            Content::Missing => Some(ChosenOptions::default()),
            Content::TooLarge | Content::NotRead(_) => None,
        }
    }

    pub fn keep_an_option(&self, option: (&str, &Data)) -> Result<(), NotKept> {
        let chosen = self.chosen_options().ok_or(NotKept::NotRead)?;
        let text = chosen.with(option).text().ok_or(NotKept::NotRead)?;
        fs::create_dir_all(&self.root)
            .and_then(|()| write_whole(&self.path_of(FILE_OF_THE_SETTINGS), &text))
            .map_err(|cause| NotKept::NotSaved(cause.kind()))
    }

    fn write_if_missing(&self, (file, text): (&str, &str)) -> io::Result<()> {
        if self.holds(file) {
            Ok(())
        } else {
            write_whole(&self.path_of(file), text)
        }
    }

    pub fn make_ready_for(&self, program: &Path) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        self.write_if_missing((FIRST_FILE, ""))?;
        self.write_if_missing((FILE_THAT_POINTS_TO_THE_GUIDE, POINTS_TO_THE_GUIDE))?;
        let guide = guide_naming(program);
        self.write_if_missing((FILE_OF_THE_GUIDE, &guide))?;
        let place = self.path_of(FILE_OF_THE_GUIDE);
        match fs::read_to_string(&place) {
            Ok(held) if held != guide && is_a_guide_that_hanji_wrote(&held) => {
                write_whole(&place, &guide)
            }
            Ok(_) | Err(_) => Ok(()),
        }
    }

    #[must_use]
    pub fn read(&self, language: &Language) -> Option<ReadFiles> {
        ReadFiles::of_the_user(
            language,
            |file| self.holds(file),
            |file| self.content_of(file),
        )
    }
}
