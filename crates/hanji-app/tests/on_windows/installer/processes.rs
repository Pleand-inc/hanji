#![cfg(test)]

use crate::stage::answer_of_powershell;

fn processes_with(filter: &str) -> Vec<String> {
    let told = answer_of_powershell(&format!(
        "Get-CimInstance Win32_Process -Filter \"{filter}\" \
         | ForEach-Object {{ \"$($_.Name) $($_.ProcessId) $($_.CreationDate.Ticks)\" }}"
    ));
    let mut processes: Vec<String> = told.lines().map(str::to_owned).collect();
    processes.sort();
    processes
}

pub fn programs_of_hanji() -> Vec<String> {
    processes_with("Name LIKE 'hanji%'")
}

pub fn consoles_of_hanji() -> Vec<String> {
    processes_with("Name = 'OpenConsole.exe'")
}

pub fn holder_and_its_programs(holder: &str) -> Vec<String> {
    processes_with(&format!(
        "ProcessId = {holder} OR ParentProcessId = {holder}"
    ))
}

pub fn count_of_cmd_in(processes: &[String]) -> usize {
    let of_cmd = |process: &&String| process.starts_with("cmd.exe ");
    processes.iter().filter(of_cmd).count()
}

pub fn runs(process: &str) -> bool {
    let number = process.split(' ').nth(1).unwrap();
    processes_with(&format!("ProcessId = {number}")).contains(&process.to_owned())
}
