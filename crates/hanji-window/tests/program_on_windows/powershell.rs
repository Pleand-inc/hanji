#![cfg(test)]

use std::process::Command;

pub fn lines_of_powershell(script: &str) -> Vec<String> {
    let command = format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {script}");
    let told = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &command])
        .output()
        .unwrap();
    String::from_utf8_lossy(&told.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}
