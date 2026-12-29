#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::tabs::{Opening, TabChange};
use hanji_protocol::terminal::End;
use hanji_protocol::viewer::{FromViewer, Prompt, Secret, Session, Tell};

use crate::agents::{ASKS_FOR_MARKS, Agent, IS_IDLE};
use crate::commands_of_an_agent::opens_with_its_secret_in;
use crate::plan::LOG_FINDS_NO_ROOM;
use crate::viewer::{Viewer, opening};
use crate::world::{World, wait_until};

const SECRET: &str = "s3cr3t-7f";

#[test]
fn each_kind_of_event_is_in_the_log() {
    let mut world = World::planned("events");
    world.plan.viewers = 1;
    world.start();
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exit 3");
    viewer.until_it_ended(tab.agent);
    let request = viewer.begins_to_open(Opening {
        folder: "/nowhere".to_owned(),
        ..opening(&["/bin/cat"])
    });
    assert!(matches!(
        viewer.outcome_of(request),
        Outcome::Refused(Refusal::FolderMissing { .. })
    ));
    Viewer::over(world.connection(), Purpose::Attach).until_it_is_closed();
    drop(viewer);
    world.wait_for_the_log("a viewer that left", |line| line.kind == "viewer-left");
    world.end();
    let log = world.log();
    let program = world.programs_that_ran()[0];
    let version = Some(env!("CARGO_PKG_VERSION").to_owned());
    for (kind, is_it) in [
        (
            "holder-started",
            log.iter()
                .any(|line| line.kind == "holder-started" && line.version == version),
        ),
        (
            "program-ended",
            log.iter()
                .any(|line| line.kind == "program-ended" && line.process == Some(program)),
        ),
        (
            "viewer-attached",
            log.iter()
                .any(|line| line.kind == "viewer-attached" && line.viewer.is_some()),
        ),
        (
            "request-failed",
            log.iter().any(|line| {
                line.kind == "request-failed" && line.result.as_deref() == Some("folder-missing")
            }),
        ),
        (
            "limit-reached",
            log.iter().any(|line| {
                line.kind == "limit-reached" && line.limit.as_deref() == Some("too-many-viewers")
            }),
        ),
        (
            "holder-ended",
            log.iter().any(|line| {
                line.kind == "holder-ended" && line.version == version && line.status == Some(0)
            }),
        ),
    ] {
        assert!(is_it, "{kind} is not in {}", world.text_of_the_log());
    }
    assert!(world.text_of_the_log().contains("{\"status\":3}"));
}

#[test]
fn nothing_that_passed_through_a_terminal_is_in_the_log() {
    let mut world = World::planned("secret");
    let folder = world.base.join(SECRET);
    fs::create_dir(&folder).unwrap();
    fs::write(
        world.home().join(".zshrc"),
        format!("PS1='> '; export WORD={SECRET}\n"),
    )
    .unwrap();
    world.start();
    let mut viewer = world.viewer();
    let request = viewer.begins_to_open(Opening {
        folder: folder.to_str().unwrap().to_owned(),
        ..opening(&[
            "/bin/sh",
            "-c",
            &format!(
                "echo $HANJI_AGENT_SECRET > {}
                 printf '\\033]2;{SECRET}\\007{SECRET}'; read line; exit 0",
                world.path("secret-of-the-agent")
            ),
        ])
    });
    let tab = viewer.tab_of(request);
    world.agent_reports_the_session("secret-of-the-agent", SECRET);
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, SECRET);
    viewer.changes(TabChange::Name {
        tab: tab.number,
        name: SECRET.to_owned(),
    });
    viewer.types(tab.agent, &format!("{SECRET}\n"));
    assert_eq!(viewer.until_it_ended(tab.agent), End::Status(0));
    viewer.changes(TabChange::Close {
        tab: tab.number,
        is_confirmed: true,
    });
    world.end();
    assert!(!world.text_of_the_log().contains(SECRET));
}

#[test]
fn nothing_of_a_prompt_and_of_the_told_texts_is_in_the_log() {
    let mut world = World::named("secret-texts");
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    let prompt = Prompt {
        text: SECRET.to_owned(),
        folder: Some(format!("/work/{SECRET}")),
    };
    world.agent_reports_the_prompt("secret", prompt.clone());
    viewer.until_the_texts_are(tab, [SECRET, SECRET]);
    world.agent_tells("secret", (Some(SECRET), Some(SECRET)));
    let mut stranger = world.reporter();
    let of_no_agent = Secret::new("made up".to_owned());
    let reported = stranger.ask(|request| {
        FromViewer::Session(Session {
            request,
            secret: of_no_agent.clone(),
            session: "s1".to_owned(),
            prompt: Some(prompt),
        })
    });
    assert_eq!(reported, Outcome::Refused(Refusal::SessionRefused));
    let told = stranger.ask(|request| {
        FromViewer::Tell(Tell {
            request,
            secret: of_no_agent,
            asked: Some(SECRET.to_owned()),
            place: Some(SECRET.to_owned()),
        })
    });
    assert_eq!(told, Outcome::Refused(Refusal::TellRefused));
    world.end();
    assert!(!world.text_of_the_log().contains(SECRET));
}

#[test]
fn a_text_that_was_taken_is_in_the_log_with_its_session_and_its_count_and_a_refused_one_is_not() {
    let session = "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98";
    let of_no_tab = "0e6d3b18-94fc-4a25-b7d1-68c2f5a0e937";
    let mut world = World::named("taken-texts");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    Agent::that_says((&world, &mut viewer), session, &said);
    for text in ["aaaaaaaaaaaa\u{3}\n", "한글"] {
        assert_eq!(world.sends_a_text(session, text), Outcome::Accepted);
    }
    assert_eq!(
        world.sends_a_text(of_no_tab, "한글"),
        Outcome::Refused(Refusal::SessionUnknown)
    );
    world.end();
    let taken = world
        .log()
        .into_iter()
        .filter(|line| line.kind == "text-taken")
        .map(|line| (line.session, line.bytes))
        .collect::<Vec<_>>();
    assert_eq!(
        taken,
        [12, 6].map(|bytes| (Some(session.to_owned()), Some(bytes)))
    );
    assert!(!world.text_of_the_log().contains(of_no_tab));
}

#[test]
fn nothing_of_a_sent_text_is_in_the_log() {
    let mut world = World::named("secret-sent-text");
    let mut viewer = world.viewer();
    Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    assert_eq!(world.sends_a_text("s1", SECRET), Outcome::Accepted);
    assert_eq!(
        world.sends_a_text("s2", SECRET),
        Outcome::Refused(Refusal::SessionUnknown)
    );
    world.end();
    assert!(!world.text_of_the_log().contains(SECRET));
}

#[test]
fn a_failed_start_is_in_the_log_without_its_words() {
    let world = World::named("secret-start");
    let mut viewer = world.viewer();
    let name = format!("/nowhere/{SECRET}");
    for (folder, program, result) in [
        (name.as_str(), "/bin/cat", "folder-missing"),
        ("/", name.as_str(), "command-missing"),
    ] {
        let request = viewer.begins_to_open(Opening {
            folder: folder.to_owned(),
            ..opening(&[program])
        });
        assert!(matches!(viewer.outcome_of(request), Outcome::Refused(_)));
        world.wait_for_the_log(result, |line| line.result.as_deref() == Some(result));
    }
    assert!(!world.text_of_the_log().contains(SECRET));
}

#[test]
fn a_log_that_cannot_be_opened_at_the_start_stops_nothing_and_is_told_later() {
    let mut world = World::planned("closed-log");
    let logs = world.base.join("logs");
    fs::create_dir(&logs).unwrap();
    fs::set_permissions(&logs, Permissions::from_mode(0o500)).unwrap();
    world.start();
    let mut viewer = world.viewer();
    viewer.opens_lines("exec cat");
    fs::set_permissions(&logs, Permissions::from_mode(0o700)).unwrap();
    drop(world.viewer());
    wait_until("an entry", || !world.log().is_empty());
    assert!(world.log()[0].dropped_before.is_some());
}

#[test]
fn entries_that_found_no_room_are_counted_with_the_next_one() {
    let world = World::named("full-log");
    world.viewer().ping();
    world.wait_for_the_log("the first viewer that left", |line| {
        line.kind == "viewer-left"
    });
    world.holds(LOG_FINDS_NO_ROOM);
    let mut viewer = world.viewer();
    viewer.opens_lines("exec cat");
    viewer.opens_lines("exec cat");
    world.holds_no_more(LOG_FINDS_NO_ROOM);
    drop(world.viewer());
    world.wait_for_the_log("the count", |line| line.dropped_before == Some(3));
    viewer.ping();
}
