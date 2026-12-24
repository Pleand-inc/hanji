#![cfg(test)]

use std::fs;

use hanji_protocol::tabs::Opening;

use crate::viewer::opening;
use crate::world::World;

const FILE_OF_THE_FOLDER: &str = "a-file-of-the-folder";
const PROMPT: &str = ">";

#[test]
fn a_shell_at_its_prompt_runs_the_line_that_ends_with_the_key_enter() {
    let world = World::named("line-for-the-shell");
    fs::write(world.home().join(FILE_OF_THE_FOLDER), "").unwrap();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(Opening {
        folder: world.home().display().to_string(),
        ..opening(&["/bin/cat"])
    });
    let tab = viewer.tab_of(request);
    let drawer = viewer.opens_a_drawer_in(tab.number);
    viewer.shows(&[drawer]);
    viewer.until_it_shows(drawer, PROMPT);

    viewer.types(drawer, "ls\r");

    viewer.until_it_shows(drawer, &format!("{PROMPT} ls\n{FILE_OF_THE_FOLDER}"));
}
