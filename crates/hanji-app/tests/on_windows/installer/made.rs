#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};

pub const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
pub const GIVEN_FILES: [&str; 7] = [
    "hanji.exe",
    "hanji-app.exe",
    "hanji-holder.exe",
    "hanji-enclave.exe",
    "conpty.dll",
    "OpenConsole.exe",
    "LICENSE-of-the-console-host.txt",
];
pub const FILE_OF_A_BUILD: &str = "hanji.pdb";
pub const SCRIPT: &str = "crates/hanji-window/installer/make-the-installer.ts";
pub const FOLDER_OF_THE_KEPT_LICENSES: &str = "crates/hanji-window/installer/licenses";
pub const LIBRARY_WITHOUT_A_LICENSE: [&str; 2] = ["windows-permissions", "0.2.4"];

const FOLDER_OF_THE_INSTALLER: &str = "HANJI_INSTALLER_OF_THE_TEST";
const HIGHER_VERSION: &str = "1000.0.0";
const LOWER_VERSION: &str = "0.0.1";
const START_OF_THE_VERSION: &str = "\nversion = \"";

pub type Marks = BTreeMap<String, u64>;

pub fn marks_of_the_files_with(is_wanted: impl Fn(&str) -> bool, folder: &Path) -> Marks {
    fs::read_dir(folder)
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().unwrap().is_file())
        .map(|entry| (entry.file_name().into_string().unwrap(), entry.path()))
        .filter(|(name, _)| is_wanted(name))
        .map(|(name, file)| {
            let mut mark = DefaultHasher::new();
            fs::read(file).unwrap().hash(&mut mark);
            (name, mark.finish())
        })
        .collect()
}

pub fn marks_of_the_files_in(folder: &Path) -> Marks {
    marks_of_the_files_with(|_| true, folder)
}

fn folder_of_the_copies() -> PathBuf {
    env::temp_dir().join(format!("hanji-copies-{}", process::id()))
}

pub struct Made {
    folder: PathBuf,
}

impl Made {
    pub fn of_this_run() -> Self {
        let folder = env::var_os(FOLDER_OF_THE_INSTALLER).unwrap_or_else(|| {
            panic!("name the folder of the installer in {FOLDER_OF_THE_INSTALLER}")
        });
        Self {
            folder: folder.into(),
        }
    }

    pub fn of_a_higher_version() -> Self {
        Self::of_the_version(HIGHER_VERSION)
    }

    pub fn of_a_lower_version() -> Self {
        Self::of_the_version(LOWER_VERSION)
    }

    fn of_the_version(version: &str) -> Self {
        let made = Self {
            folder: folder_of_the_copies().join(format!("installer-{version}")),
        };
        if !made.folder.is_dir() {
            let copy = CopyOfTheRepository::of_the_version(version);
            let ran = copy.makes_an_installer(&copy.programs(), &made.folder);
            assert!(ran.status.success(), "{ran:?}");
        }
        made
    }

    pub fn installers_in(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).into_iter().flatten();
        entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| Path::new(name).extension().is_some_and(|end| end == "exe"))
            .collect()
    }

    pub fn name_of_the_installer(&self) -> String {
        let [name]: [String; 1] = Self::installers_in(&self.folder).try_into().unwrap();
        name
    }

    pub fn installer(&self) -> PathBuf {
        self.folder.join(self.name_of_the_installer())
    }

    pub fn version(&self) -> String {
        let name = self.name_of_the_installer();
        let version = name.strip_prefix("hanji-setup-").unwrap();
        version.strip_suffix(".exe").unwrap().to_owned()
    }

    pub fn folder_of_the_files(&self) -> PathBuf {
        self.folder.join("files")
    }

    pub fn marks(&self) -> Marks {
        marks_of_the_files_in(&self.folder_of_the_files())
    }

    pub fn text_of_the_notices(&self) -> String {
        fs::read_to_string(self.folder_of_the_files().join(NOTICES)).unwrap()
    }
}

pub struct CopyOfTheRepository {
    folder: PathBuf,
    version: String,
}

pub fn repository() -> PathBuf {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    own.ancestors().nth(2).unwrap().to_owned()
}

fn runs(command: &mut Command) {
    let ran = command.output().unwrap();
    assert!(ran.status.success(), "{command:?}: {ran:?}");
}

impl CopyOfTheRepository {
    pub fn of_the_version(version: &str) -> Self {
        let folder = folder_of_the_copies().join(format!("repository-{version}"));
        if !folder.is_dir() {
            let copy = Self::write_into(&folder, version);
            copy.writes_its_programs();
            return copy;
        }
        Self {
            folder,
            version: version.to_owned(),
        }
    }

    fn write_into(folder: &Path, version: &str) -> Self {
        runs(
            Command::new("git")
                .args(["checkout-index", "--all"])
                .arg(format!(
                    "--prefix={}/",
                    folder.display().to_string().replace('\\', "/")
                ))
                .current_dir(repository()),
        );
        let copy = Self {
            folder: folder.to_owned(),
            version: version.to_owned(),
        };
        copy.changes("Cargo.toml", |text| {
            let (before, from_the_version) = text.split_once(START_OF_THE_VERSION).unwrap();
            let (_, after) = from_the_version.split_once('"').unwrap();
            format!("{before}{START_OF_THE_VERSION}{version}\"{after}")
        });
        let kept = format!(
            "{FOLDER_OF_THE_KEPT_LICENSES}/{}/LICENSE-MIT",
            LIBRARY_WITHOUT_A_LICENSE.join("-")
        );
        copy.changes(&kept, |text| format!("{text}\nof the copy {version}\n"));
        runs(
            Command::new("cargo")
                .args(["update", "--workspace"])
                .current_dir(folder),
        );
        copy
    }

    pub fn changes(&self, file: &str, change: impl FnOnce(&str) -> String) {
        let file = self.folder.join(file);
        let before = fs::read_to_string(&file).unwrap();
        let after = change(&before);
        assert_ne!(before, after);
        fs::write(file, after).unwrap();
    }

    pub fn renames(&self, before: &str, after: &str) {
        fs::rename(self.folder.join(before), self.folder.join(after)).unwrap();
    }

    pub fn programs(&self) -> PathBuf {
        self.folder.join("programs")
    }

    fn writes_its_programs(&self) {
        let programs = self.programs();
        fs::create_dir(&programs).unwrap();
        let given = Made::of_this_run().folder_of_the_files();
        for name in GIVEN_FILES {
            let mut bytes = fs::read(given.join(name)).unwrap();
            bytes.extend(self.version.as_bytes());
            fs::write(programs.join(name), bytes).unwrap();
        }
        fs::write(programs.join(FILE_OF_A_BUILD), "left by a build").unwrap();
        fs::write(programs.join(NOTICES), "another text").unwrap();
    }

    pub fn room_of_the_script(&self) -> PathBuf {
        self.folder.join("room-of-the-script")
    }

    pub fn makes_an_installer(&self, programs: &Path, output: &Path) -> Output {
        let room = self.room_of_the_script();
        fs::create_dir_all(&room).unwrap();
        Command::new("node")
            .arg(self.folder.join(SCRIPT))
            .args([programs, output])
            .env("RUNNER_TEMP", room)
            .output()
            .unwrap()
    }
}
