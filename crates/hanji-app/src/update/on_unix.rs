use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use hanji_system::User;
use hanji_system::files::exchange;

use crate::update::failure::Failure;
use crate::update::take_away;
use crate::update::version::Version;

pub const KIND_OF_THE_FILE: &str = ".pkg";
const APP_IN_THE_PACKAGE: &str = "hanji.pkg/Payload/Hanji.app";
const START_OF_THE_REQUIREMENT: &str = "designated => ";
const VERSION_OF_THE_APP: &str = "CFBundleShortVersionString";
const OLDEST_MACOS: &str = "LSMinimumSystemVersion";

fn said_by(program: &str, words: &[&OsStr]) -> Result<String, String> {
    let output = Command::new(program)
        .args(words)
        .output()
        .map_err(|cause| format!("{program}: {cause}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

fn numbers_of(version: &str) -> [u32; 3] {
    let mut numbers = version
        .trim()
        .split('.')
        .map_while(|part| part.parse().ok());
    [(); 3].map(|()| numbers.next().unwrap_or_default())
}

fn property_of(app: &Path, name: &str) -> Result<String, Failure> {
    let properties = app.join("Contents/Info.plist");
    said_by(
        "/usr/bin/plutil",
        &[
            "-extract".as_ref(),
            name.as_ref(),
            "raw".as_ref(),
            properties.as_os_str(),
        ],
    )
    .map(|said| said.trim().to_owned())
    .map_err(Failure::NotExchanged)
}

fn requirement_of(app: &Path) -> Result<String, String> {
    let said = said_by(
        "/usr/bin/codesign",
        &[
            "--display".as_ref(),
            "--requirements".as_ref(),
            "-".as_ref(),
            app.as_os_str(),
        ],
    )?;
    said.lines()
        .find_map(|line| line.strip_prefix(START_OF_THE_REQUIREMENT))
        .map(|requirement| format!("={requirement}"))
        .ok_or(said)
}

fn refuse_another_signature(app: &Path, installed: &Path) -> Result<(), String> {
    let requirement = requirement_of(installed)?;
    said_by(
        "/usr/bin/codesign",
        &[
            "--verify".as_ref(),
            "--strict".as_ref(),
            "--test-requirement".as_ref(),
            requirement.as_ref(),
            app.as_os_str(),
        ],
    )
    .map(drop)
}

fn refuse_another_version(app: &Path, version: Version) -> Result<(), Failure> {
    if Version::of(&property_of(app, VERSION_OF_THE_APP)?) == Some(version) {
        Ok(())
    } else {
        Err(Failure::NotTheFileOfTheRelease)
    }
}

fn refuse_an_app_for_a_newer_mac(app: &Path, version: Version) -> Result<(), Failure> {
    let oldest = property_of(app, OLDEST_MACOS)?;
    let own = said_by("/usr/bin/sw_vers", &["-productVersion".as_ref()])
        .map_err(Failure::NotExchanged)?;
    if numbers_of(&oldest) > numbers_of(&own) {
        Err(Failure::ForANewerMac(version, oldest))
    } else {
        Ok(())
    }
}

fn refused(cause: io::Error) -> Failure {
    if cause.kind() == ErrorKind::PermissionDenied {
        Failure::NotAllowed(cause)
    } else {
        cause.into()
    }
}

fn beside(installed: &Path) -> PathBuf {
    let user = User::of_this_program();
    installed.with_file_name(format!(".Hanji-next-{user}.app"))
}

pub fn left_beside(installed: &Path) -> Option<PathBuf> {
    let beside = beside(installed);
    take_away(&beside).err().map(|_| beside)
}

pub fn lines_on_the_holder(version: Version, in_use: Version) -> Vec<String> {
    if version < in_use {
        vec![format!("탭을 맡은 프로그램은 {in_use} 버전 그대로예요")]
    } else {
        Vec::new()
    }
}

pub fn install(package: &Path, (version, installed): (Version, &Path)) -> Result<(), Failure> {
    let unpacked = package.with_extension("unpacked");
    said_by(
        "/usr/sbin/pkgutil",
        &[
            "--expand-full".as_ref(),
            package.as_os_str(),
            unpacked.as_os_str(),
        ],
    )
    .map_err(Failure::NotExchanged)?;
    let app = unpacked.join(APP_IN_THE_PACKAGE);
    refuse_another_signature(&app, installed).map_err(Failure::AnotherSignature)?;
    refuse_another_version(&app, version)?;
    refuse_an_app_for_a_newer_mac(&app, version)?;
    let beside = beside(installed);
    fs::create_dir(&beside).map_err(refused)?;
    said_by("/usr/bin/ditto", &[app.as_os_str(), beside.as_os_str()])
        .map_err(Failure::NotExchanged)?;
    let apps = installed.parent().unwrap_or(installed);
    let group = fs::metadata(apps)?.gid().to_string();
    for (program, change) in [("/usr/bin/chgrp", group.as_str()), ("/bin/chmod", "g+w")] {
        said_by(
            program,
            &["-R".as_ref(), change.as_ref(), beside.as_os_str()],
        )
        .map_err(Failure::NotExchanged)?;
    }
    exchange(&beside, installed).map_err(refused)
}
