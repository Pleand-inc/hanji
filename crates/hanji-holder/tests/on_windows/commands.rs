use std::fs;

use hanji_protocol::answer::{Outcome, Refusal};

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
fn a_program_that_no_folder_holds_opens_no_tab_and_is_named() {
    let world = World::named("no-such-program");
    let mut viewer = world.viewer();
    let missing = Refusal::CommandMissing {
        program: "nowhere-at-all".to_owned(),
    };
    assert_eq!(
        viewer.asks_to_open(&["nowhere-at-all"]),
        Outcome::Refused(missing)
    );
    assert_eq!(viewer.tabs, Some(Vec::new()));
}
