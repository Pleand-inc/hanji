#![cfg(test)]

use std::process::Command;

fn told_by(program: &str, arguments: &[&str]) -> String {
    let told = Command::new(program).args(arguments).output().unwrap();
    String::from_utf8(told.stdout).unwrap()
}

fn descriptors_of(process: &str) -> Vec<(String, String)> {
    let text = told_by("/usr/sbin/lsof", &["-n", "-P", "-p", process, "-F", "fn"]);
    let mut descriptors = Vec::new();
    let mut number = String::new();
    for line in text.lines() {
        match line.split_at(1) {
            ("f", rest) => rest.clone_into(&mut number),
            ("n", rest) => descriptors.push((number.clone(), rest.to_owned())),
            _ => {}
        }
    }
    descriptors.retain(|(number, _)| number.parse::<u32>().is_ok());
    descriptors
}

pub fn has_its_terminal_three_times_and_nothing_else(program: i32) {
    let process = program.to_string();
    let terminal = told_by("/bin/ps", &["-o", "tty=", "-p", &process]);
    let terminal = format!("/dev/{}", terminal.trim());
    let expected = ["0", "1", "2"].map(|number| (number.to_owned(), terminal.clone()));
    assert_eq!(descriptors_of(&process), expected);
}
