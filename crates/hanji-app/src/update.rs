pub mod failure;
#[cfg(unix)]
#[path = "update/on_unix.rs"]
mod on_this_system;
#[cfg(windows)]
#[path = "update/on_windows.rs"]
mod on_this_system;
pub mod release;
pub mod version;

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use hanji_configuration::output::Output;
use hanji_system::files::make_folder;
use hanji_system::{Failure as OfTheSystem, Lock};

use crate::update::failure::Failure;
use crate::update::release::Fetching;
use crate::update::version::Version;

pub const UPDATE: &str = "update";
const FROM: &str = "--from";
const LOCK: &str = "update.lock";
const FILES: &str = "update";
const USAGE: &str = "hanji update [<version>]
hanji update --from <folder>";

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Wanted {
    Newest,
    Version(Version),
    Folder(PathBuf),
}

#[derive(Debug)]
pub struct InstalledHanji {
    pub in_use: Version,
    pub program: PathBuf,
    pub place: PathBuf,
    pub folder: PathBuf,
    pub curl: PathBuf,
}

fn called_wrongly(what: &str) -> Output {
    Output::called_wrongly(&format!("{what}\n{USAGE}"))
}

fn print(printed: &mut impl Write, line: &str) -> Result<(), Failure> {
    writeln!(printed, "{line}")
        .and_then(|()| printed.flush())
        .map_err(Failure::NotPrinted)
}

fn take_away(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => Err(cause),
        Ok(()) | Err(_) => Ok(()),
    }
}

impl Wanted {
    pub fn with(arguments: &[String]) -> Result<Self, Output> {
        let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
        match words.as_slice() {
            [] => Ok(Self::Newest),
            [FROM] => Err(called_wrongly("a folder is needed after `--from`")),
            [FROM, folder] => Ok(Self::Folder(folder.into())),
            [version] => Version::of(version)
                .map(Self::Version)
                .ok_or_else(|| called_wrongly(&format!("`{version}` is no version such as 0.8.0"))),
            other => Err(called_wrongly(&format!(
                "`update {}` is not known",
                other.join(" ")
            ))),
        }
    }
}

impl InstalledHanji {
    fn is_that_of_the_program(&self) -> bool {
        let place = fs::canonicalize(&self.place);
        let program = fs::canonicalize(&self.program);
        place.is_ok_and(|place| program.is_ok_and(|program| program.starts_with(place)))
    }

    fn lock(&self) -> Result<Lock, Failure> {
        make_folder(&self.folder).map_err(io::Error::from)?;
        Lock::take(&self.folder.join(LOCK)).map_err(|refused| match refused {
            OfTheSystem::HeldByAnother => Failure::AnotherGoesOn,
            OfTheSystem::PathTooLong(_)
            | OfTheSystem::NoMoreOfTheSystem(_)
            | OfTheSystem::Refused(_) => io::Error::from(refused).into(),
        })
    }

    fn install(&self, wanted: &Wanted, printed: &mut impl Write) -> Result<(), Failure> {
        let fetching = Fetching {
            curl: self.curl.clone(),
            into: self.folder.join(FILES),
        };
        make_folder(&fetching.into).map_err(io::Error::from)?;
        let file = fetching.file_named_by(wanted)?;
        let version = file.version;
        match wanted {
            Wanted::Newest if version <= self.in_use => {
                let in_use = self.in_use;
                return print(
                    printed,
                    &format!("지금 쓰는 {in_use} 버전보다 새 버전이 없어요"),
                );
            }
            Wanted::Version(asked) if version != *asked => {
                return Err(Failure::NotTheFileOfTheRelease);
            }
            Wanted::Newest | Wanted::Version(_) => {
                print(printed, &format!("{version} 버전을 받고 있어요"))?;
            }
            Wanted::Folder(_) => {}
        }
        let fetched = fetching.fetch(&file, wanted)?;
        print(printed, &format!("{version} 버전을 설치하고 있어요"))?;
        on_this_system::install(&fetched, (version, &self.place))?;
        print(printed, &format!("hanji를 {version} 버전으로 바꿨어요"))?;
        print(
            printed,
            &format!("hanji를 종료했다가 다시 열면 {version} 버전으로 열려요. 탭은 그대로 있어요"),
        )?;
        on_this_system::lines_on_the_holder(version, self.in_use)
            .iter()
            .try_for_each(|line| print(printed, line))
    }

    pub fn update(
        &self,
        wanted: &Wanted,
        printed: &mut impl Write,
    ) -> Result<Option<PathBuf>, Failure> {
        if !self.is_that_of_the_program() {
            return Err(Failure::NotInstalled);
        }
        let lock = self.lock()?;
        let files = self.folder.join(FILES);
        take_away(&files)?;
        if let Some(left) = on_this_system::left_beside(&self.place) {
            return Err(Failure::Stays(left));
        }
        let done = match wanted {
            Wanted::Version(version) if *version == self.in_use => {
                print(printed, &format!("이미 {version} 버전을 쓰고 있어요"))
            }
            Wanted::Newest | Wanted::Version(_) | Wanted::Folder(_) => {
                self.install(wanted, printed)
            }
        };
        let left = on_this_system::left_beside(&self.place);
        let taken_away = take_away(&files);
        drop(lock);
        done?;
        taken_away?;
        Ok(left)
    }
}
