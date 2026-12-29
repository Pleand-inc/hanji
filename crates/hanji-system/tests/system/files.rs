use std::fs;
use std::io::Write;

use hanji_system::files::{
    close_file_to_others, continued_for_its_user, emptied_for_its_user, may_be_run,
};

use crate::room::{Room, mode_of, set_mode};

#[test]
fn a_file_is_emptied_or_continued_for_its_user_alone() {
    let room = Room::for_the_test("files");
    let file = room.at("file");
    fs::write(&file, "old").unwrap();
    set_mode(&file, 0o644);
    let mut emptied = emptied_for_its_user(&file).unwrap();
    assert_eq!(mode_of(&file), 0o600);
    emptied.write_all(b"a").unwrap();
    set_mode(&file, 0o644);
    let mut continued = continued_for_its_user(&file).unwrap();
    assert_eq!(mode_of(&file), 0o600);
    continued.write_all(b"b").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "ab");
}

#[test]
fn a_file_that_others_may_read_is_closed_to_them() {
    let room = Room::for_the_test("open-file");
    let file = room.at("file");
    fs::write(&file, "").unwrap();
    set_mode(&file, 0o644);
    close_file_to_others(&file).unwrap();
    assert_eq!(mode_of(&file), 0o600);
}

#[test]
fn a_file_may_be_run_and_a_folder_may_not() {
    let room = Room::for_the_test("programs");
    let file = room.at("program");
    fs::write(&file, "").unwrap();
    set_mode(&file, 0o600);
    assert!(!may_be_run(&file));
    set_mode(&file, 0o700);
    assert!(may_be_run(&file));
    assert!(!may_be_run(room.path()));
}
