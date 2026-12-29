use std::fs;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::tabs::Tab;

use crate::programs::command_interpreter;
use crate::world::World;

#[test]
fn a_program_is_found_in_a_folder_that_the_path_alone_names() {
    let world = World::with_a_folder_of_its_path("path", |folder| {
        fs::copy(command_interpreter(), folder.join("only-here.exe")).unwrap();
    });
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["only-here", "/c", "echo found"]);
    viewer.until_it_has_the_line(terminal, "found");
}

#[test]
fn a_file_of_the_command_interpreter_is_started() {
    let world = World::with_a_folder_of_its_path("shim", |folder| {
        fs::write(folder.join("shim.cmd"), "@echo from-a-shim\r\n").unwrap();
    });
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["shim"]);
    viewer.until_it_has_the_line(terminal, "from-a-shim");
}

#[test]
fn a_file_with_the_ending_bat_is_started() {
    let world = World::with_a_folder_of_its_path("batch", |folder| {
        fs::write(folder.join("batch.bat"), "@echo from-a-batch\r\n").unwrap();
    });
    let mut viewer = world.viewer();
    let terminal = viewer.opens(&["batch"]);
    viewer.until_it_has_the_line(terminal, "from-a-batch");
}

fn answer_and_tabs_after_asking_for(world: &World, program: &str) -> (Outcome, Option<Vec<Tab>>) {
    let mut viewer = world.viewer();
    let answer = viewer.asks_to_open(&[program]);
    (answer, viewer.tabs)
}

fn named_as_missing_without_a_tab(program: &str) -> (Outcome, Option<Vec<Tab>>) {
    let missing = Refusal::CommandMissing {
        program: program.to_owned(),
    };
    (Outcome::Refused(missing), Some(Vec::new()))
}

#[test]
fn a_program_that_no_folder_holds_opens_no_tab_and_is_named_where_the_path_holds_no_wsl() {
    let mut world = World::whose_path_is_one_folder("no-such-program", |_| {});
    world.start();
    assert_eq!(
        answer_and_tabs_after_asking_for(&world, "nowhere-at-all"),
        named_as_missing_without_a_tab("nowhere-at-all")
    );
}

#[test]
fn a_file_whose_ending_the_holder_was_not_given_is_no_program() {
    let mut world = World::whose_path_is_one_folder("endings", |folder| {
        fs::copy(command_interpreter(), folder.join("only-here.exe")).unwrap();
    });
    world.has("PATHEXT", ".CMD");
    world.start();
    assert_eq!(
        answer_and_tabs_after_asking_for(&world, "only-here"),
        named_as_missing_without_a_tab("only-here")
    );
}
