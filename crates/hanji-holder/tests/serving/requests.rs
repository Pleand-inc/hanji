#![cfg(test)]

use std::fs;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::holder::{Clipboard, FromHolder};
use hanji_protocol::numbers::Size;
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::{BlockedBy, End, State, Status};
use hanji_protocol::viewer::{FromViewer, Prompt, Secret, Session, StartReport, StartResult, Tell};
use serde::Deserialize;

use crate::commands_of_an_agent::{ASKED, PLACE, opens_with_its_secret_in};
use crate::connections::{
    READINGS_AFTER_WHICH_NOTHING_MORE_FITS, begins_to_read_wide_rows, viewer_that_showed_wide_rows,
};
use crate::viewer::{NO_SCREEN, PLACE_OF_A_NEW_TAB, ROOM, Viewer, room};
use crate::world::World;

const EVERYTHING_THAT_IS_TOLD: &str =
    "read line; printf 'a line\\033]2;a title\\007\\033]7501;state=done\\033\\\\\\007'; exec cat";

fn is_told_everything(viewer: &mut Viewer, agent: hanji_protocol::numbers::TerminalNumber) {
    viewer.until_it_reports(agent, Status::Done);
    viewer.until("the title", |viewer| {
        viewer.terminals[&agent].title.as_deref() == Some("a title")
    });
    viewer.until("the bell", |viewer| {
        viewer.got.contains(&FromHolder::Bell(agent))
    });
}

#[test]
fn a_viewer_is_told_what_a_program_does_in_a_terminal_that_it_shows_or_does_not() {
    let world = World::named("told");
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines(EVERYTHING_THAT_IS_TOLD).agent;
    let mut other = world.viewer();
    viewer.shows(&[agent]);
    viewer.types(agent, "\n");
    viewer.until_it_shows(agent, "a line");
    let picture = viewer.picture(agent);
    assert_eq!((picture.oldest_row(), picture.first_row()), (0, 0));
    is_told_everything(&mut viewer, agent);
    is_told_everything(&mut other, agent);
    assert_eq!(other.screens_of(agent), NO_SCREEN);
}

#[test]
fn a_text_that_a_program_copies_goes_to_the_viewers_that_show_it() {
    let world = World::named("copies");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines("read line; printf '\\033]52;c;YWJj\\033\\\\\\007'; exec cat")
        .agent;
    viewer.shows(&[agent]);
    let mut other = world.viewer();
    viewer.types(agent, "\n");
    let copied = FromHolder::Clipboard(Clipboard {
        terminal: agent,
        text: "abc".to_owned(),
    });
    viewer.until("the text", |viewer| viewer.got.contains(&copied));
    other.until("the bell after it", |viewer| {
        viewer.got.contains(&FromHolder::Bell(agent))
    });
    other.ping();
    assert!(!other.got.contains(&copied));
}

#[test]
fn another_viewer_is_told_of_a_new_tab_and_of_each_change_of_its_terminal() {
    let world = World::named("both-told");
    let mut viewer = world.viewer();
    let mut other = world.viewer();
    let tab = viewer.opens_lines(
        "printf '\\033]2;a title\\007\\033]7501;state=done\\033\\\\'; read line; exit 0",
    );
    let new = room(100, 30);
    viewer.shows_in(new, &[tab.agent]);
    viewer.types(tab.agent, "\n");
    for viewer in [&mut viewer, &mut other] {
        assert_eq!(viewer.until_it_ended(tab.agent), End::Status(0));
        assert_eq!(viewer.tab(tab.number).agent, tab.agent);
        assert!(viewer.got.iter().any(|message| {
            matches!(message, FromHolder::Terminal(told)
                if told.title.as_deref() == Some("a title") && told.size == Some(new.size))
        }));
        viewer.until_it_reports(tab.agent, Status::Done);
    }
}

#[test]
fn every_record_of_an_agent_reaches_the_viewer() {
    let world = World::named("helpers");
    let mut viewer = world.viewer();
    let agent = viewer
        .opens_lines(
            "printf '\\033]7501;state=working\\033\\\\'
             printf '\\033]7501;state=blocked:kind=permission:id=task/1\\033\\\\'
             read line; printf '\\033]7501;state=working\\033\\\\'; exec cat",
        )
        .agent;
    viewer.until("both records", |viewer| {
        viewer.terminals[&agent].records.len() == 2
    });
    let records = &viewer.terminals[&agent].records;
    assert_eq!(
        (records[0].status, records[0].id.as_deref()),
        (Status::Working, None)
    );
    assert_eq!(
        (records[1].status, records[1].id.as_deref()),
        (Status::Blocked, Some("task/1"))
    );
    assert_eq!(records[1].kind, Some(BlockedBy::Permission));
    let reported_first = records.clone();
    viewer.types(agent, "\n");
    viewer.until("the records in another order", |viewer| {
        viewer.terminals[&agent].records != reported_first
    });
    let order = viewer.terminals[&agent]
        .records
        .iter()
        .map(|record| (record.status, record.id.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(
        order,
        [(Status::Blocked, Some("task/1")), (Status::Working, None)]
    );
}

#[test]
fn of_two_texts_that_a_program_copies_while_nothing_more_fits_the_last_one_comes() {
    let world = World::named("copies-twice");
    let (mut silent, wide) = viewer_that_showed_wide_rows(&world);
    let agent = silent
        .opens_lines(
            "echo ready
             for text in b25l dHdv
             do read line; printf '\\033]52;c;%s\\033\\\\\\007' $text
             done; exec cat",
        )
        .agent;
    silent.shows(&[wide, agent]);
    silent.until_it_shows(agent, "ready");
    silent.ping();
    begins_to_read_wide_rows(&mut silent, (wide, READINGS_AFTER_WHICH_NOTHING_MORE_FITS));
    let mut other = world.viewer();
    for _ in 0..2 {
        other.forgets();
        other.types(agent, "\n");
        other.until("the bell after a text", |viewer| {
            viewer.got.contains(&FromHolder::Bell(agent))
        });
    }
    silent.until("a text", |viewer| {
        viewer
            .got
            .iter()
            .any(|message| matches!(message, FromHolder::Clipboard(_)))
    });
    silent.types(agent, "after the texts");
    silent.until_it_shows(agent, "after the texts");
    silent.ping();
    let copied = silent
        .got
        .iter()
        .filter_map(|message| {
            if let FromHolder::Clipboard(copied) = message {
                Some(copied.text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(copied, ["two"]);
}

#[test]
fn a_wrong_secret_and_a_wrong_session_get_the_same_name() {
    let world = World::named("session-refused");
    let mut viewer = world.viewer();
    let file = world.path("secret");
    viewer.opens_lines(&format!("echo $HANJI_AGENT_SECRET > {file}; exec cat"));
    world.wait_for_the_file("secret", "\n");
    let right = world.file("secret").trim().to_owned();
    let mut reporter = world.reporter();
    for (secret, session) in [("made up", "s1"), (right.as_str(), "--continue")] {
        let outcome = reporter.ask(|request| {
            FromViewer::Session(Session {
                request,
                secret: Secret::new(secret.to_owned()),
                session: session.to_owned(),
                prompt: None,
            })
        });
        assert_eq!(outcome, Outcome::Refused(Refusal::SessionRefused));
    }
}

#[test]
fn a_telling_with_a_wrong_secret_gets_its_name_and_changes_no_tab() {
    let world = World::named("tell-refused");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let outcome = world.reporter().ask(|request| {
        FromViewer::Tell(Tell {
            request,
            secret: Secret::new("made up".to_owned()),
            asked: Some(ASKED.to_owned()),
            place: Some(PLACE.to_owned()),
        })
    });
    assert_eq!(outcome, Outcome::Refused(Refusal::TellRefused));
    viewer.ping();
    assert_eq!(viewer.tabs, [tab]);
}

#[test]
fn an_agent_reports_a_prompt_and_tells_the_texts_of_its_tab() {
    let world = World::named("prompt-and-texts");
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    let folder = Some("/work/shop".to_owned());
    let text = "테스트를 돌려 줘".to_owned();
    world.agent_reports_the_prompt("secret", Prompt { text, folder });
    viewer.until_the_texts_are(tab, ["테스트를 돌려 줘", "shop"]);
    world.agent_tells("secret", (Some(ASKED), Some(PLACE)));
    viewer.until_the_texts_are(tab, [ASKED, PLACE]);
}

#[test]
fn a_telling_names_one_text_or_none() {
    let world = World::named("one-text");
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    world.agent_tells("secret", (Some(ASKED), None));
    viewer.until_the_texts_are(tab, [ASKED, PLACE_OF_A_NEW_TAB]);
    world.agent_tells("secret", (None, Some(PLACE)));
    viewer.until_the_texts_are(tab, [ASKED, PLACE]);
    world.agent_tells("secret", (None, None));
    viewer.ping();
    viewer.until_the_texts_are(tab, [ASKED, PLACE]);
}

#[test]
fn each_viewer_gets_the_place_text_and_not_the_asked_text_of_a_tab_with_a_given_name() {
    let world = World::named("not-asked");
    let mut viewer = world.viewer();
    let tab = opens_with_its_secret_in(&world, &mut viewer, "secret");
    viewer.changes(TabChange::Name {
        tab,
        name: "로그인".to_owned(),
    });
    let mut other = world.viewer();
    world.agent_tells("secret", (Some(ASKED), Some(PLACE)));
    for viewer in [&mut viewer, &mut other] {
        viewer.until_the_texts_are(tab, ["로그인", PLACE]);
        assert!(!format!("{:?}", viewer.got).contains(ASKED));
    }
}

#[test]
fn an_agent_that_is_started_goes_through_its_states_in_order() {
    let mut world = World::named("states");
    let agent = world.viewer().opens_lines("exit 3").agent;
    world.start_again();
    let mut viewer = world.viewer();
    assert_eq!(viewer.starts(agent), Outcome::Accepted);
    viewer.until_it_ended(agent);
    let mut states = viewer
        .got
        .iter()
        .filter_map(|message| {
            if let FromHolder::Terminal(told) = message {
                Some(told.state)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    states.dedup();
    assert_eq!(
        states,
        [
            State::NotStarted,
            State::Starting,
            State::Running,
            State::Ended(End::Status(3))
        ]
    );
}

#[test]
fn each_kind_of_terminal_without_a_program_can_be_started() {
    let mut world = World::named("without-a-program");
    let go = world.path("go");
    let not_started = world
        .viewer()
        .opens_lines(&format!("[ -e {go} ] || exit 1; exec cat"))
        .agent;
    world.start_again();
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines(&format!("[ -e {go} ] || exit 1; exec cat"));
    viewer.until_it_ended(tab.agent);
    let drawer = viewer.opens_a_drawer_in(tab.number);
    viewer.types(drawer, "exit 1\n");
    viewer.until_it_ended(drawer);
    fs::write(go, "").unwrap();
    for terminal in [not_started, tab.agent, drawer] {
        assert_eq!(viewer.starts(terminal), Outcome::Accepted);
        assert_eq!(viewer.state_of(terminal), Some(State::Running));
    }
}

#[test]
fn a_terminal_message_names_the_size_from_the_first_program_on() {
    let mut world = World::named("size-told");
    let agent = world.viewer().opens_lines("read line").agent;
    world.start_again();
    let mut viewer = world.viewer();
    assert_eq!(viewer.starts(agent), Outcome::Accepted);
    viewer.types(agent, "\n");
    viewer.until_it_ended(agent);
    let mut told = viewer
        .got
        .iter()
        .filter_map(|message| {
            if let FromHolder::Terminal(told) = message {
                Some((told.state, told.size))
            } else {
                None
            }
        })
        .filter(|(state, _)| *state != State::Starting)
        .collect::<Vec<_>>();
    told.dedup();
    let size = Some(Size {
        columns: 80,
        rows: 24,
    });
    assert_eq!(
        told,
        [
            (State::NotStarted, None),
            (State::Running, size),
            (State::Ended(End::Status(0)), size)
        ]
    );
}

#[test]
fn a_room_for_a_terminal_that_is_not_shown_is_answered_by_nothing() {
    let world = World::named("room-not-shown");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.ping();
    viewer.forgets();
    viewer.has_room(tab.agent, room(100, 30));
    let named = viewer.changes(TabChange::Name {
        tab: tab.number,
        name: "a".to_owned(),
    });
    assert_eq!(named, Outcome::Accepted);
    assert!(
        matches!(
            viewer.got.as_slice(),
            [FromHolder::Tabs(tabs), FromHolder::Answer(_)] if tabs[0].name == "a"
        ),
        "{:?}",
        viewer.got
    );
    viewer.ping();
    assert_eq!(viewer.terminals[&tab.agent].size, Some(ROOM.size));
}

#[derive(Deserialize)]
struct WayBack {
    secret: String,
}

#[derive(Deserialize)]
struct OrderOfAStart {
    way_back: WayBack,
}

fn secret_of_the_start_told_in(world: &World, file: &str) -> String {
    world.wait_for_the_file(file, "\n");
    let order: OrderOfAStart = serde_json::from_str(&world.file(file)).unwrap();
    order.way_back.secret
}

#[test]
fn a_report_of_a_start_that_does_not_go_on_gets_a_name_and_changes_nothing() {
    let mut world = World::planned("start-report");
    let startup = format!("print -r -- \"$HANJI_START\" > {}\n", world.path("order"));
    fs::write(world.home().join(".zshrc"), startup).unwrap();
    world.start();
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines("exec cat").agent;
    let secret = secret_of_the_start_told_in(&world, "order");
    viewer.ping();
    viewer.forgets();
    let mut reporter = world.reporter();
    for secret in ["made up", &secret] {
        let outcome = reporter.ask(|request| {
            FromViewer::StartReport(StartReport {
                request,
                secret: Secret::new(secret.to_owned()),
                result: StartResult::CommandMissing,
            })
        });
        assert_eq!(outcome, Outcome::Refused(Refusal::TerminalUnknown));
    }
    viewer.ping();
    assert!(
        !viewer
            .got
            .iter()
            .any(|message| matches!(message, FromHolder::Terminal(_)))
    );
    assert_eq!(viewer.state_of(agent), Some(State::Running));
}
