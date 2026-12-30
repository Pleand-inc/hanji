use std::env;
use std::fs;
use std::os::windows::fs::symlink_dir;
use std::path::{Path, PathBuf};

use hanji_system::files::keep_folder_for;
use hanji_system::places::{configuration_of_hanji_in, folder_of_hanji_in, logs_of_hanji_in};
use hanji_system::{FolderFailure, User};

use super::rights::{open_to_everyone, the_user_the_system_and_administrators, who_may_use};
use crate::room::Room;

#[test]
fn the_folders_lie_in_the_home_folder() {
    let home = Path::new(r"C:\Users\person");
    assert_eq!(
        folder_of_hanji_in(home),
        Path::new(r"C:\Users\person\AppData\Local\hanji")
    );
    assert_eq!(
        logs_of_hanji_in(home),
        Path::new(r"C:\Users\person\AppData\Local\hanji\logs")
    );
    assert_eq!(
        configuration_of_hanji_in(home),
        Path::new(r"C:\Users\person\AppData\Roaming\hanji")
    );
}

#[test]
fn the_folders_of_this_user_lie_where_windows_says() {
    let home = env::home_dir().unwrap();
    let told = |variable| PathBuf::from(env::var_os(variable).unwrap()).join("hanji");
    assert_eq!(folder_of_hanji_in(&home), told("LOCALAPPDATA"));
    assert_eq!(configuration_of_hanji_in(&home), told("APPDATA"));
}

#[test]
fn a_missing_folder_is_made_for_its_user_alone() {
    let room = Room::for_the_test("missing-folder");
    let folder = room.at(r"above\hanji");
    keep_folder_for(&User::of_this_program(), &folder).unwrap();
    assert_eq!(
        who_may_use(&folder),
        the_user_the_system_and_administrators()
    );
}

#[test]
fn a_folder_that_others_may_enter_is_closed_to_them() {
    let room = Room::for_the_test("open-folder");
    open_to_everyone(room.path());
    keep_folder_for(&User::of_this_program(), room.path()).unwrap();
    assert_eq!(
        who_may_use(room.path()),
        the_user_the_system_and_administrators()
    );
}

#[test]
fn a_symbolic_link_to_a_folder_of_the_user_is_refused() {
    let room = Room::for_the_test("linked-folder");
    let link = room.at("hanji");
    fs::create_dir(room.at("elsewhere")).unwrap();
    symlink_dir(room.at("elsewhere"), &link).unwrap();
    let failure = keep_folder_for(&User::of_this_program(), &link).unwrap_err();
    assert!(matches!(failure, FolderFailure::NotOwned));
}

#[test]
fn a_file_at_the_place_of_the_folder_is_refused() {
    let room = Room::for_the_test("file-for-a-folder");
    let file = room.at("hanji");
    fs::write(&file, "").unwrap();
    let failure = keep_folder_for(&User::of_this_program(), &file).unwrap_err();
    assert!(matches!(failure, FolderFailure::NotAFolder));
}
