#![cfg(test)]

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
pub const SHELL: &str = "/bin/sh";
#[cfg(windows)]
pub const SHELL: &str = r"C:\Program Files\Git\usr\bin\sh.exe";

#[cfg(unix)]
pub const FOLDER_OF_THE_SYSTEM: &str = "/usr/share";
#[cfg(windows)]
pub const FOLDER_OF_THE_SYSTEM: &str = r"C:\Windows";

#[cfg(unix)]
pub fn starts_alone(program: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    command
}

#[cfg(windows)]
pub fn starts_alone(program: &Path) -> Command {
    use std::os::windows::process::CommandExt;

    const WITHOUT_A_CONSOLE: u32 = 0x0800_0000;
    let mut command = Command::new(program);
    command
        .env("PATH", r"C:\Program Files\Git\usr\bin;C:\Windows\System32")
        .creation_flags(WITHOUT_A_CONSOLE);
    command
}

#[cfg(unix)]
pub fn date_in_days(days: u32) -> Command {
    let mut command = Command::new("/bin/date");
    command.args(["-u", &format!("-v+{days}d")]);
    command
}

#[cfg(windows)]
pub fn date_in_days(days: u32) -> Command {
    let mut command = Command::new(r"C:\Program Files\Git\usr\bin\date.exe");
    command.args(["-u", "-d", &format!("+{days} days")]);
    command
}

#[cfg(unix)]
pub fn temporary_folder() -> PathBuf {
    std::fs::canonicalize(env::temp_dir()).unwrap()
}

#[cfg(windows)]
pub fn temporary_folder() -> PathBuf {
    env::temp_dir()
}

#[cfg(unix)]
pub fn line_that_prints_ran_42_and_writes_it_into(file: &Path) -> String {
    format!("echo ran $((40 + 2)) | tee '{}'\r", file.display())
}

#[cfg(windows)]
pub fn line_that_prints_ran_42_and_writes_it_into(file: &Path) -> String {
    format!(">\"{0}\" echo ran 4^2& type \"{0}\"\r", file.display())
}
