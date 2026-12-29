#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Output;

use super::computer::{Computer, marks_of_the_installed_files};
use super::made::{
    CopyOfTheRepository, FILE_OF_A_BUILD, FOLDER_OF_THE_KEPT_LICENSES, GIVEN_FILES,
    LIBRARY_WITHOUT_A_LICENSE, Made, NOTICES, SCRIPT, marks_of_the_files_in,
};
use crate::room::Room;

const START_OF_THE_HASH: &str = "\"8a5a6711";
const START_OF_ANOTHER_HASH: &str = "\"00000000";

fn assert_no_installer_was_made(ran: &Output, output: &Path, said: &str) {
    let complaint = String::from_utf8_lossy(&ran.stderr);
    assert!(!ran.status.success(), "{complaint}");
    assert!(complaint.contains(said), "{complaint}");
    assert_eq!(Made::installers_in(output), Vec::<String>::new());
}

#[test]
#[ignore = "it takes a copy of the repository and the compiler of the installer"]
fn the_installer_holds_the_files_of_its_folder_and_the_notices_of_the_script_alone() {
    let made = Made::of_a_higher_version();
    let copy = CopyOfTheRepository::of_the_version("1000.0.0");
    assert_eq!(made.name_of_the_installer(), "hanji-setup-1000.0.0.exe");
    let mut given = marks_of_the_files_in(&copy.programs());
    given.remove(FILE_OF_A_BUILD).unwrap();
    let another_text = given.remove(NOTICES).unwrap();

    let _computer = Computer::with_the_installed("made", &made);

    let mut installed = marks_of_the_installed_files();
    let notices = installed.remove(NOTICES).unwrap();
    assert_eq!(installed, given);
    assert_ne!(notices, another_text);
    assert_eq!(Some(&notices), made.marks().get(NOTICES));
}

#[test]
#[ignore = "it takes a copy of the repository"]
fn a_folder_without_one_of_the_six_files_makes_no_installer() {
    let copy = CopyOfTheRepository::of_the_version("0.0.2");
    let room = Room::for_the_test("without-a-file");
    let output = room.at("output");
    for missing in GIVEN_FILES {
        let folder = room.at("programs");
        fs::create_dir(&folder).unwrap();
        for name in GIVEN_FILES.into_iter().filter(|name| *name != missing) {
            fs::copy(copy.programs().join(name), folder.join(name)).unwrap();
        }

        let ran = copy.makes_an_installer(&folder, &output);

        assert_no_installer_was_made(&ran, &output, &format!("holds no {missing}"));
        fs::remove_dir_all(folder).unwrap();
    }
}

#[test]
#[ignore = "it takes a copy of the repository"]
fn a_library_whose_license_is_kept_for_another_version_makes_no_installer() {
    let copy = CopyOfTheRepository::of_the_version("0.0.3");
    let [name, version] = LIBRARY_WITHOUT_A_LICENSE;
    copy.renames(
        &format!("{FOLDER_OF_THE_KEPT_LICENSES}/{name}-{version}"),
        &format!("{FOLDER_OF_THE_KEPT_LICENSES}/{name}-0.2.3"),
    );
    let room = Room::for_the_test("without-a-license");
    let output = room.at("output");

    let ran = copy.makes_an_installer(&copy.programs(), &output);

    assert_no_installer_was_made(&ran, &output, &format!("{name} {version}"));
}

#[test]
#[ignore = "it takes a copy of the repository and the compiler of the installer"]
fn a_compiler_with_another_hash_is_not_started_and_makes_no_installer() {
    let copy = CopyOfTheRepository::of_the_version("0.0.4");
    copy.changes(SCRIPT, |text| {
        text.replace(START_OF_THE_HASH, START_OF_ANOTHER_HASH)
    });
    let room = Room::for_the_test("another-compiler");
    let output = room.at("output");

    let ran = copy.makes_an_installer(&copy.programs(), &output);

    assert_no_installer_was_made(&ran, &output, "the SHA-256 is 8a5a6711");
    let rooms: Vec<_> = fs::read_dir(copy.room_of_the_script()).unwrap().collect();
    assert_eq!(rooms.len(), 1);
    for room in rooms {
        let mut left = fs::read_dir(room.unwrap().path()).unwrap();
        assert!(left.next().is_none());
    }
}
