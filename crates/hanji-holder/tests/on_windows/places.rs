#![cfg(test)]

use std::fs;

use crate::rights::{open_to_everyone, the_user_the_system_and_administrators, who_may_use};
use crate::world::World;

fn assert_the_records_and_the_log_of_a_tab_are_in_the_folder_of(world: &mut World) {
    world.viewer().opens(&["cmd.exe"]);
    world.end();
    assert!(world.folder.join("records.json").is_file());
    let log = fs::read_to_string(world.folder.join(r"logs\holder.log")).unwrap();
    assert!(log.contains("holder-started"), "{log}");
}

#[test]
fn the_records_and_the_log_are_with_the_local_data_of_the_user() {
    let mut world = World::in_the_folder_of_the_user("places");
    assert_the_records_and_the_log_of_a_tab_are_in_the_folder_of(&mut world);
}

#[test]
fn the_folder_with_the_local_data_is_for_its_user_alone() {
    let world = World::in_the_folder_of_the_user("rights-of-the-folder");
    assert_eq!(
        who_may_use(&world.folder),
        the_user_the_system_and_administrators()
    );
}

#[test]
fn a_named_folder_that_everyone_may_read_is_closed_and_holds_all_that_is_written() {
    let mut world = World::planned("named-folder");
    let local_data = world.room.at("local-data");
    fs::create_dir(&local_data).unwrap();
    world.has_its_local_data_in(local_data.clone());
    fs::create_dir(&world.folder).unwrap();
    open_to_everyone(&world.folder);
    world.start();
    assert_eq!(
        who_may_use(&world.folder),
        the_user_the_system_and_administrators()
    );
    assert_the_records_and_the_log_of_a_tab_are_in_the_folder_of(&mut world);
    assert!(!local_data.join("hanji").exists());
}
