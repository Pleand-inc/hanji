use std::fmt;
use std::fs::{self, DirBuilder};
use std::io::{self, Read};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};

use nix::fcntl::{FcntlArg, OFlag, fcntl};

use crate::holder::taking_over::is_newer;

const FOLDER_IN_THE_HOME: &str = "Library/Application Support/hanji";
const FOLDER_OF_THE_JOBS: &str = "Library/LaunchAgents";
const NAME_OF_THE_JOB: &str = "kr.co.salesmaker.hanji.holder";
const NAME_OF_THE_PROGRAM: &str = "hanji-holder";
const NAME_OF_THE_PROGRAM_OF_THE_ENCLAVE: &str = "hanji-enclave";
const OF_THE_NEXT_VERSION: &str = "next";
const WORD_THAT_REPORTS_A_SESSION: &str = "report";
const WORD_THAT_ASKS_FOR_THE_VERSION: &str = "--version";
const MOST_BYTES_OF_THE_LINE_OF_A_VERSION: usize = 1_024;
const FOLDER: &str = "--folder";
const NAME_OF_THE_SOCKET: &str = "holder.sock";
const LAUNCHCTL: &str = "/bin/launchctl";
const FOR_THE_USER_ALONE: u32 = 0o700;
const SECONDS_TO_END: u8 = 10;
const STATUS_OF_A_JOB_THAT_IS_SWITCHED_OFF: i32 = 119;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Job {
    pub launchctl: PathBuf,
    pub folder_of_the_jobs: PathBuf,
    pub domain: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Installation {
    pub folder: PathBuf,
    pub folder_of_the_programs: PathBuf,
    pub job: Option<Job>,
}

#[derive(Debug)]
pub enum Failure {
    ProgramMissing,
    NotStartedFromHere,
    NotPrepared(io::Error),
    NoLaunchctl(io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramMissing => formatter.write_str("the program of the holder is missing"),
            Self::NotStartedFromHere => {
                formatter.write_str("the holder of a named folder is not started by the app")
            }
            Self::NotPrepared(cause) => {
                write!(formatter, "the holder was not prepared: {cause}")
            }
            Self::NoLaunchctl(cause) => write!(formatter, "launchctl did not start: {cause}"),
        }
    }
}

fn written_for_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[must_use]
pub fn quoted_for_the_shell(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', r"'\''"))
}

fn put_in_place(path: &Path, make: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    let new = path.with_added_extension("new");
    make(&new)?;
    fs::rename(&new, path)
}

#[must_use]
pub fn is_switched_off(status: ExitStatus) -> bool {
    status.code() == Some(STATUS_OF_A_JOB_THAT_IS_SWITCHED_OFF)
}

#[derive(Debug)]
pub struct AskedForItsVersion {
    program: Child,
    says: ChildStdout,
}

impl AskedForItsVersion {
    fn of(program: &Path) -> Option<Self> {
        let mut program = Command::new(program)
            .arg(WORD_THAT_ASKS_FOR_THE_VERSION)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let says = program.stdout.take()?;
        Some(Self { program, says })
    }

    pub fn is_ended(&mut self) -> bool {
        !matches!(self.program.try_wait(), Ok(None))
    }

    pub fn version(&mut self) -> Option<String> {
        fcntl(&self.says, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).ok()?;
        let mut line = [0; MOST_BYTES_OF_THE_LINE_OF_A_VERSION];
        let count = self.says.read(&mut line).ok()?;
        let line = str::from_utf8(line.get(..count)?).ok()?;
        line.split_whitespace().nth(1).map(str::to_owned)
    }
}

impl Drop for AskedForItsVersion {
    fn drop(&mut self) {
        self.program
            .kill()
            .and_then(|()| self.program.try_wait())
            .map_or_else(drop, drop);
    }
}

impl Installation {
    #[must_use]
    pub fn in_the_home(home: &Path, (programs, user): (PathBuf, u32)) -> Self {
        Self {
            folder: home.join(FOLDER_IN_THE_HOME),
            folder_of_the_programs: programs,
            job: Some(Job {
                launchctl: LAUNCHCTL.into(),
                folder_of_the_jobs: home.join(FOLDER_OF_THE_JOBS),
                domain: format!("gui/{user}"),
            }),
        }
    }

    #[must_use]
    pub fn in_a_folder(folder: PathBuf, programs: PathBuf) -> Self {
        Self {
            folder,
            folder_of_the_programs: programs,
            job: None,
        }
    }

    #[must_use]
    pub fn socket(&self) -> PathBuf {
        self.folder.join(NAME_OF_THE_SOCKET)
    }

    fn program_in_its_folder(&self) -> PathBuf {
        self.folder.join(NAME_OF_THE_PROGRAM)
    }

    #[must_use]
    pub fn command_that_reports_a_session(&self) -> String {
        if self.job.is_some() {
            let program = quoted_for_the_shell(&self.program_in_its_folder());
            return format!("{program} {WORD_THAT_REPORTS_A_SESSION}");
        }
        let program = self.folder_of_the_programs.join(NAME_OF_THE_PROGRAM);
        let program = quoted_for_the_shell(&program);
        let folder = quoted_for_the_shell(&self.folder);
        format!("{program} {WORD_THAT_REPORTS_A_SESSION} {FOLDER} {folder}")
    }

    #[must_use]
    pub fn has_its_program(&self) -> bool {
        self.folder_of_the_programs
            .join(NAME_OF_THE_PROGRAM)
            .is_file()
    }

    fn make_the_folder(&self) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(FOR_THE_USER_ALONE)
            .create(&self.folder)
    }

    fn copy_from_the_bundle(&self, name: &str, place: &Path) -> io::Result<()> {
        put_in_place(place, |new| {
            fs::copy(self.folder_of_the_programs.join(name), new).map(|_| ())
        })
    }

    fn put_the_programs(&self, place_of: impl Fn(PathBuf) -> PathBuf) -> io::Result<()> {
        self.make_the_folder()?;
        let of_the_enclave = place_of(self.folder.join(NAME_OF_THE_PROGRAM_OF_THE_ENCLAVE));
        if let Err(cause) =
            self.copy_from_the_bundle(NAME_OF_THE_PROGRAM_OF_THE_ENCLAVE, &of_the_enclave)
        {
            eprintln!(
                "hanji-app: the program of the enclave was not put beside the holder: {cause}"
            );
        }
        self.copy_from_the_bundle(NAME_OF_THE_PROGRAM, &place_of(self.program_in_its_folder()))
    }

    pub fn lay_the_new_version_ready(&self) -> Result<(), Failure> {
        self.put_the_programs(|place| place.with_added_extension(OF_THE_NEXT_VERSION))
            .map_err(Failure::NotPrepared)
    }

    #[must_use]
    pub fn property_list(&self) -> String {
        let program = self.program_in_its_folder();
        let program = written_for_xml(&program.to_string_lossy());
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{NAME_OF_THE_JOB}</string>
  <key>Program</key>
  <string>{program}</string>
  <key>KeepAlive</key>
  <dict>
    <key>SuccessfulExit</key>
    <false/>
  </dict>
  <key>ProcessType</key>
  <string>Interactive</string>
  <key>ExitTimeOut</key>
  <integer>{SECONDS_TO_END}</integer>
</dict>
</plist>
"#
        )
    }

    fn place_of_the_property_list(job: &Job) -> PathBuf {
        job.folder_of_the_jobs
            .join(format!("{NAME_OF_THE_JOB}.plist"))
    }

    fn job(&self) -> Result<&Job, Failure> {
        self.job.as_ref().ok_or(Failure::NotStartedFromHere)
    }

    fn asked_of_launchctl(&self, words: &[&str]) -> Result<Child, Failure> {
        let mut command = Command::new(&self.job()?.launchctl);
        command
            .args(words)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command.spawn().map_err(Failure::NoLaunchctl)
    }

    pub fn ask_for_the_version_in_its_folder(&self) -> Result<Option<AskedForItsVersion>, Failure> {
        self.job()?;
        if !self.has_its_program() {
            return Err(Failure::ProgramMissing);
        }
        Ok(AskedForItsVersion::of(&self.program_in_its_folder()))
    }

    pub fn load(&self, version: &str, present: Option<&str>) -> Result<Child, Failure> {
        let job = self.job()?;
        if present.is_none_or(|present| is_newer(version, present)) {
            self.put_the_programs(|place| place)
                .map_err(Failure::NotPrepared)?;
        }
        let place = Self::place_of_the_property_list(job);
        fs::create_dir_all(&job.folder_of_the_jobs)
            .and_then(|()| put_in_place(&place, |new| fs::write(new, self.property_list())))
            .map_err(Failure::NotPrepared)?;
        self.asked_of_launchctl(&["bootstrap", &job.domain, &place.to_string_lossy()])
    }

    pub fn start_what_is_loaded(&self) -> Result<Child, Failure> {
        let job = self.job()?;
        let target = format!("{}/{NAME_OF_THE_JOB}", job.domain);
        self.asked_of_launchctl(&["kickstart", &target])
    }
}
