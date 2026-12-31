use std::fmt::Write as _;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use crate::update::Wanted;
use crate::update::failure::Failure;
use crate::update::on_this_system::KIND_OF_THE_FILE;
use crate::update::version::Version;

const RELEASES: &str = "https://github.com/Pleand-inc/hanji/releases";
const CHECKSUMS: &str = "SHA256SUMS";
const START_OF_THE_NAME: &str = "hanji-setup-";
const NOT_THERE: &str = "404";
const WORDS_OF_EACH_DOWNLOAD: [&str; 17] = [
    "--disable",
    "--silent",
    "--show-error",
    "--fail",
    "--location",
    "--proto",
    "=https",
    "--proto-redir",
    "=https",
    "--connect-timeout",
    "30",
    "--speed-limit",
    "1",
    "--speed-time",
    "30",
    "--write-out",
    "%{http_code}",
];

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FileOfARelease {
    pub version: Version,
    checksum: String,
}

#[derive(Debug)]
pub struct Fetching {
    pub curl: PathBuf,
    pub into: PathBuf,
}

enum NotFetched {
    NotThere(String),
    Refused(String),
}

fn failed_download(refused: NotFetched) -> Failure {
    match refused {
        NotFetched::NotThere(said) | NotFetched::Refused(said) => Failure::NotDownloaded(said),
    }
}

fn copied(folder: &Path, (name, place): (&str, &Path)) -> Result<(), Failure> {
    match fs::copy(folder.join(name), place) {
        Ok(_) => Ok(()),
        Err(cause) if cause.kind() == ErrorKind::NotFound => {
            Err(Failure::Lacks(folder.to_owned(), name.to_owned()))
        }
        Err(cause) => Err(cause.into()),
    }
}

fn checksum_of(file: &Path) -> io::Result<String> {
    let mut written = String::new();
    for byte in Sha256::digest(fs::read(file)?) {
        write!(written, "{byte:02x}").map_err(io::Error::other)?;
    }
    Ok(written)
}

impl FileOfARelease {
    #[must_use]
    pub fn named_in(checksums: &str) -> Option<Self> {
        checksums.lines().find_map(|line| {
            let (checksum, name) = line.split_once("  ")?;
            let version = name
                .strip_prefix(START_OF_THE_NAME)?
                .strip_suffix(KIND_OF_THE_FILE)?;
            Some(Self {
                version: Version::of(version)?,
                checksum: checksum.to_owned(),
            })
        })
    }

    #[must_use]
    pub fn name(&self) -> String {
        format!("{START_OF_THE_NAME}{}{KIND_OF_THE_FILE}", self.version)
    }
}

impl Fetching {
    fn download(&self, address: &str, place: &Path) -> Result<(), NotFetched> {
        let output = Command::new(&self.curl)
            .args(WORDS_OF_EACH_DOWNLOAD)
            .arg("--output")
            .arg(place)
            .arg(address)
            .stdin(Stdio::null())
            .output()
            .map_err(|cause| NotFetched::Refused(cause.to_string()))?;
        if output.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&output.stderr).into_owned();
        if String::from_utf8_lossy(&output.stdout).trim() == NOT_THERE {
            Err(NotFetched::NotThere(said))
        } else {
            Err(NotFetched::Refused(said))
        }
    }

    pub fn file_named_by(&self, wanted: &Wanted) -> Result<FileOfARelease, Failure> {
        let place = self.into.join(CHECKSUMS);
        match wanted {
            Wanted::Newest => self
                .download(&format!("{RELEASES}/latest/download/{CHECKSUMS}"), &place)
                .map_err(failed_download)?,
            Wanted::Version(version) => self
                .download(
                    &format!("{RELEASES}/download/v{version}/{CHECKSUMS}"),
                    &place,
                )
                .map_err(|refused| match refused {
                    NotFetched::NotThere(_) => Failure::NoSuchVersion(*version),
                    NotFetched::Refused(said) => Failure::NotDownloaded(said),
                })?,
            Wanted::Folder(folder) => copied(folder, (CHECKSUMS, &place))?,
        }
        FileOfARelease::named_in(&fs::read_to_string(&place)?)
            .ok_or(Failure::NotTheFileOfTheRelease)
    }

    pub fn fetch(&self, file: &FileOfARelease, wanted: &Wanted) -> Result<PathBuf, Failure> {
        let name = file.name();
        let place = self.into.join(&name);
        match wanted {
            Wanted::Newest | Wanted::Version(_) => self
                .download(
                    &format!("{RELEASES}/download/v{}/{name}", file.version),
                    &place,
                )
                .map_err(failed_download)?,
            Wanted::Folder(folder) => copied(folder, (&name, &place))?,
        }
        if checksum_of(&place)? == file.checksum {
            Ok(place)
        } else {
            Err(Failure::NotTheFileOfTheRelease)
        }
    }
}
