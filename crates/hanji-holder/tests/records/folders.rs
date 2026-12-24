use std::fs;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;

use hanji_holder::records::{FolderFailure, folder_in, keep_folder_for, trust_folder_in};

use crate::room::{Room, mode_of, set_mode};

fn user_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().uid()
}

#[test]
fn the_folders_lie_in_the_home_folder() {
    let folder = folder_in(Path::new("/Users/me"));
    assert_eq!(
        folder,
        Path::new("/Users/me/Library/Application Support/hanji")
    );
    assert_eq!(trust_folder_in(&folder), folder.join("trust"));
}

#[test]
fn a_missing_folder_is_made_for_its_user_alone() {
    let room = Room::for_the_test("missing-folder");
    let folder = room.at("above/hanji");
    keep_folder_for(user_of(room.path()), &folder).unwrap();
    assert_eq!(mode_of(&folder), 0o700);
}

#[test]
fn a_folder_that_others_may_enter_is_closed_to_them() {
    let room = Room::for_the_test("open-folder");
    set_mode(room.path(), 0o755);
    keep_folder_for(user_of(room.path()), room.path()).unwrap();
    assert_eq!(mode_of(room.path()), 0o700);
}

#[test]
fn a_folder_of_another_user_is_refused_and_left_as_it_is() {
    let room = Room::for_the_test("folder-of-another");
    set_mode(room.path(), 0o755);
    let failure = keep_folder_for(user_of(room.path()) + 1, room.path()).unwrap_err();
    assert!(matches!(failure, FolderFailure::NotOwned));
    assert_eq!(failure.to_string(), "folder-not-owned");
    assert_eq!(mode_of(room.path()), 0o755);
}

#[test]
fn a_symbolic_link_to_a_folder_of_the_user_is_refused() {
    let room = Room::for_the_test("linked-folder");
    let link = room.at("hanji");
    fs::create_dir(room.at("elsewhere")).unwrap();
    symlink(room.at("elsewhere"), &link).unwrap();
    let failure = keep_folder_for(user_of(room.path()), &link).unwrap_err();
    assert!(matches!(failure, FolderFailure::NotOwned));
}

#[test]
fn a_file_at_the_place_of_the_folder_is_refused() {
    let room = Room::for_the_test("file-for-a-folder");
    let file = room.at("hanji");
    fs::write(&file, "").unwrap();
    let failure = keep_folder_for(user_of(room.path()), &file).unwrap_err();
    assert!(matches!(failure, FolderFailure::NotAFolder));
}
