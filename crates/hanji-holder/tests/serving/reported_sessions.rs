#![cfg(test)]

use hanji_protocol::answer::Outcome;
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::End;

use crate::commands_of_an_agent::PROGRAM;
use crate::viewer::{command, opening};
use crate::world::World;

fn told_by_the_hook(source: &str) -> String {
    format!(r#"{{"session_id":"s1","hook_event_name":"SessionStart","source":"{source}"}}"#)
}

fn what_the_next_start_shows((name, source): (&str, &str), shown: &str) {
    let world = World::named(name);
    let mut viewer = world.viewer();
    let told = told_by_the_hook(source);
    let lines = format!(
        "echo started >> {}; echo $(cat {}); echo '{told}' | '{PROGRAM}' report --folder '{}' > {} 2>&1
         echo ended with $? > {}
         read line; exit 1",
        world.path("starts"),
        world.path("starts"),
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
    viewer.until_it_shows(tab.agent, shown);
}

#[test]
fn an_agent_whose_hook_reports_its_session_goes_on_with_it() {
    for source in ["resume", "compact"] {
        what_the_next_start_shows((&format!("hook-{source}"), source), "resumed s1");
    }
}

#[test]
fn an_agent_whose_hook_reports_a_new_conversation_starts_anew() {
    for source in ["startup", "clear"] {
        what_the_next_start_shows((&format!("hook-{source}"), source), "started started");
    }
}
