#![cfg(test)]

use std::process::Command;

const KILOBYTES_OF_A_GIBIBYTE: u64 = 1_024 * 1_024;

pub struct Kilobytes {
    resident: u64,
    reserved: u64,
}

#[cfg(unix)]
fn question_about(process: i32) -> Command {
    let mut command = Command::new("/bin/ps");
    command.args(["-o", "rss=", "-o", "vsz=", "-p", &process.to_string()]);
    command
}

#[cfg(windows)]
fn question_about(process: i32) -> Command {
    let mut command = Command::new("powershell");
    command.args([
        "-NoProfile",
        "-Command",
        &format!(
            "Get-Process -Id {process} | ForEach-Object {{ \
             [long]($_.WorkingSet64 / 1KB); [long]($_.PagedMemorySize64 / 1KB) }}"
        ),
    ]);
    command
}

pub fn kilobytes_of(process: i32) -> Kilobytes {
    let told = question_about(process).output().unwrap();
    let text = String::from_utf8(told.stdout).unwrap();
    let mut numbers = text
        .split_whitespace()
        .map(|number| number.parse().unwrap());
    Kilobytes {
        resident: numbers.next().unwrap(),
        reserved: numbers.next().unwrap(),
    }
}

pub fn grew_by_less_than_a_gibibyte(process: i32, before: &Kilobytes) {
    let now = kilobytes_of(process);
    assert!(now.resident < before.resident + KILOBYTES_OF_A_GIBIBYTE);
    assert!(now.reserved < before.reserved + KILOBYTES_OF_A_GIBIBYTE);
}
