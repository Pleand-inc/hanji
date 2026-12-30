#![cfg(test)]

use crate::stage::answer_of_powershell;

const STARTS: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run";

pub fn start_of_hanji_at_the_sign_in() -> String {
    answer_of_powershell(&format!(
        "if (Test-Path '{STARTS}') {{ (Get-Item '{STARTS}').GetValue('hanji') }}"
    ))
}

pub fn another_start_at_the_sign_in(command: &str) {
    answer_of_powershell(&format!(
        "if (-not (Test-Path '{STARTS}')) {{ [void](New-Item -Path '{STARTS}') }}; \
         Set-ItemProperty -Path '{STARTS}' -Name hanji -Value '{command}'"
    ));
}

pub fn take_the_start_of_hanji_away() {
    if !start_of_hanji_at_the_sign_in().is_empty() {
        answer_of_powershell(&format!("Remove-ItemProperty -Path '{STARTS}' -Name hanji"));
    }
}
