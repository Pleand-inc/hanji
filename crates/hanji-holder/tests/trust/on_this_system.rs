#![cfg(test)]

use std::path::Path;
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
pub const OPENSSL: &str = "/usr/bin/openssl";
#[cfg(windows)]
pub const OPENSSL: &str = "openssl";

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
