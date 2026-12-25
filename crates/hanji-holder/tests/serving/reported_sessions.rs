#![cfg(test)]

use hanji_protocol::answer::Outcome;
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::End;

use crate::commands_of_an_agent::PROGRAM;
use crate::viewer::{command, opening};
use crate::world::World;

const TOLD_BY_THE_HOOK: &str =
    r#"{"session_id":"s1","hook_event_name":"SessionStart","source":"startup"}"#;

#[test]
fn an_agent_whose_hook_reports_its_session_goes_on_with_it() {
    let world = World::named("hook");
    let mut viewer = world.viewer();
    let lines = format!(
        "echo '{TOLD_BY_THE_HOOK}' | '{PROGRAM}' report --folder '{}' > {} 2>&1
         echo ended with $? > {}
         read line; exit 1",
        world.plan.folder.display(),
        world.path("said"),
        world.path("ended"),
    );
    let request = viewer.begins_to_open(Opening {
        resume: Some(command(&["/bin/echo", "resumed", "{session}"])),
        ..opening(&["/bin/sh", "-c", &lines])
    });
    let tab = viewer.tab_of(request);
    world.wait_for_the_file("ended", "\n");
    assert_eq!(world.file("ended"), "ended with 0\n");
    assert_eq!(world.file("said"), "");

    viewer.types(tab.agent, "\n");
    assert_eq!(viewer.until_it_ended(tab.agent), End::Status(1));
    viewer.shows(&[tab.agent]);
    assert_eq!(viewer.starts(tab.agent), Outcome::Accepted);
    viewer.until_it_shows(tab.agent, "resumed s1");
}
