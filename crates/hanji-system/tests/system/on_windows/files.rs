use std::fs;
use std::io::Write;

use hanji_system::files::{
    close_file_to_others, continued_for_its_user, emptied_for_its_user, may_be_run, synchronise,
};

use super::rights::{open_to_everyone, the_user_the_system_and_administrators, who_may_use};
use crate::room::Room;

#[test]
fn a_file_is_emptied_or_continued_for_its_user_alone() {
    let room = Room::for_the_test("files");
    let file = room.at("file");
    fs::write(&file, "old").unwrap();
    open_to_everyone(&file);
    let mut emptied = emptied_for_its_user(&file).unwrap();
    assert_eq!(who_may_use(&file), the_user_the_system_and_administrators());
    emptied.write_all(b"a").unwrap();
    open_to_everyone(&file);
    let mut continued = continued_for_its_user(&file).unwrap();
    assert_eq!(who_may_use(&file), the_user_the_system_and_administrators());
    continued.write_all(b"b").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "ab");
}

#[test]
fn a_file_that_others_may_read_is_closed_to_them() {
    let room = Room::for_the_test("open-file");
    let file = room.at("file");
    fs::write(&file, "").unwrap();
    open_to_everyone(&file);
    close_file_to_others(&file).unwrap();
    assert_eq!(who_may_use(&file), the_user_the_system_and_administrators());
}

#[test]
fn a_file_may_be_run_by_its_ending() {
    let room = Room::for_the_test("endings");
    for (name, may_run) in [
        ("a.exe", true),
        ("a.CMD", true),
        ("a.txt", false),
        ("a", false),
    ] {
        let file = room.at(name);
        fs::write(&file, "").unwrap();
        assert_eq!(may_be_run(&file), may_run, "{name}");
    }
    let folder = room.at("folder.exe");
    fs::create_dir(&folder).unwrap();
    assert!(!may_be_run(&folder));
}

#[test]
fn a_file_and_a_folder_are_synchronised() {
    let room = Room::for_the_test("synchronised");
    let file = room.at("file");
    fs::write(&file, "").unwrap();
    synchronise(&file).unwrap();
    synchronise(room.path()).unwrap();
}
