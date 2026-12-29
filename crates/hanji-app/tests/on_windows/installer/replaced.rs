#![cfg(test)]

use std::fs;
use std::process::{Child, Command, Stdio};

use hanji_system::Endpoint;

use super::computer::{Computer, folder_of_the_replaced, folder_of_the_tabs, installed_folder};
use super::made::{Made, marks_of_the_files_in};
use crate::stage::{HOLDER, wait_until};

fn starts_a_holder_without_a_tab(computer: &Computer) -> Child {
    let holder = Command::new(installed_folder().join(HOLDER))
        .arg("--folder")
        .arg(folder_of_the_tabs())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pipe = computer.person.stage.file_of_the_pipe();
    wait_until("a holder that listens", || Endpoint::connect(&pipe).is_ok());
    holder
}

#[test]
#[ignore = "it changes the hanji of the user"]
fn only_the_files_in_use_stay_and_the_next_installer_takes_them_away_when_nobody_uses_them() {
    let before = Made::of_this_run();
    let computer = Computer::with_the_installed("in-use", &before);
    let mut holder = starts_a_holder_without_a_tab(&computer);

    let after = Made::of_a_higher_version();
    computer.installs(&after);

    let folders: Vec<_> = fs::read_dir(folder_of_the_replaced())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let [folder] = folders.as_slice() else {
        panic!("{folders:?}");
    };
    let mut kept = before.marks();
    kept.retain(|name, _| name == HOLDER);
    assert_eq!(marks_of_the_files_in(folder), kept);

    holder.kill().unwrap();
    holder.wait().unwrap();
    computer.installs(&after);

    assert!(!folder_of_the_replaced().exists());
}
