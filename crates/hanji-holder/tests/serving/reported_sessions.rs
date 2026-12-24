#![cfg(test)]

use std::fs::{self, File};
use std::process::{Command, Output};

use hanji_protocol::answer::Outcome;
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::End;

use crate::viewer::{command, opening};
use crate::world::World;

const PROGRAM: &str = env!("CARGO_BIN_EXE_hanji-holder");
const TOLD_BY_THE_HOOK: &str =
    r#"{"session_id":"s1","hook_event_name":"SessionStart","source":"startup"}"#;

fn reports(world: &World, secret: Option<&str>, input: &str) -> Output {
    let file = world.path("input");
    fs::write(&file, input).unwrap();
    let mut command = Command::new(PROGRAM);
    command
        .args(["report", "--folder"])
        .arg(&world.plan.folder)
        .env_remove("HANJI_AGENT_SECRET")
        .stdin(File::open(file).unwrap());
    if let Some(secret) = secret {
        command.env("HANJI_AGENT_SECRET", secret);
    }
    command.output().unwrap()
}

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

#[test]
fn a_report_that_the_holder_cannot_take_fails_and_tells_why_beside_the_output() {
    let world = World::named("no-report");
    for (secret, input, why) in [
        (None, TOLD_BY_THE_HOOK, "HANJI_AGENT_SECRET"),
        (Some("made up"), "", "names no session"),
        (Some("made up"), r#"{"source":"startup"}"#, "session_id"),
        (Some("made up"), TOLD_BY_THE_HOOK, "session-refused"),
    ] {
        let told = reports(&world, secret, input);
        let errors = String::from_utf8(told.stderr).unwrap();
        assert!(!told.status.success(), "{why}");
        assert!(told.stdout.is_empty(), "{why}");
        assert!(errors.contains(why), "{errors}");
        assert!(!errors.contains("made up"), "{errors}");
    }
}
