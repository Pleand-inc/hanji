#![cfg(test)]

use std::io::Write;

use hanji_protocol::answer::{InputRefusal, Outcome};
use hanji_protocol::closing::Reason;
use hanji_protocol::frame::MOST_BYTES_OF_A_MESSAGE;
use hanji_protocol::numbers::{RequestNumber, TerminalNumber};
use hanji_protocol::tabs::{ChangeTabs, Command, MOST_ARGUMENTS_OF_A_COMMAND, Opening, TabChange};
use hanji_protocol::terminal::Status;
use hanji_protocol::viewer::{
    Colours, FromViewer, Input, InputSource, Rgb, Secret, Session, StartReport, StartResult, Tell,
};

use crate::agents::{Agent, IS_IDLE};
use crate::memory_of_a_process::{grew_by_less_than_a_gibibyte, kilobytes_of};
use crate::viewer::{ROOM, Viewer, opening, room};
use crate::world::{World, sending, wait_until};

const KIND_OF_INPUT: u8 = 7;
const A_KIND_THAT_IS_NONE: u8 = 200;

fn naming(tab: &hanji_protocol::tabs::Tab, step: (u64, &str)) -> FromViewer {
    FromViewer::ChangeTabs(ChangeTabs {
        request: RequestNumber(step.0),
        change: TabChange::Name {
            tab: tab.number,
            name: step.1.to_owned(),
        },
    })
}

fn input(terminal: TerminalNumber, bytes: Vec<u8>) -> Vec<u8> {
    FromViewer::Input(Input {
        terminal,
        source: InputSource::Typed,
        known_refusals_with_input_full: 0,
        bytes,
    })
    .to_bytes()
    .unwrap()
}

#[test]
fn a_message_in_pieces_is_handled_beside_the_request_of_another_viewer() {
    let world = World::named("pieces");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let mut other = world.viewer();
    for byte in naming(&tab, (900, "in pieces")).to_bytes().unwrap() {
        viewer.send_bytes(&[byte]);
        other.ping();
    }
    assert_eq!(viewer.outcome_of(RequestNumber(900)), Outcome::Accepted);
    assert_eq!(viewer.tab(tab.number).name, "in pieces");
}

#[test]
fn messages_that_arrive_together_are_handled_in_their_order() {
    let world = World::named("together");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let bytes = [(901, "a"), (902, "b"), (903, "c")]
        .into_iter()
        .flat_map(|step| naming(&tab, step).to_bytes().unwrap())
        .collect::<Vec<_>>();
    viewer.send_bytes(&bytes);
    for request in 901..=903 {
        assert_eq!(viewer.outcome_of(RequestNumber(request)), Outcome::Accepted);
    }
    assert_eq!(viewer.tab(tab.number).name, "c");
}

#[test]
fn a_message_of_the_largest_size_reaches_the_program_and_one_byte_is_a_kind_alone() {
    let world = World::named("largest");
    let mut viewer = world.viewer();
    let file = world.path("read");
    let tab = viewer.opens_lines(&format!("stty raw -echo; echo ready; exec cat > {file}"));
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "ready");
    let beside_the_bytes = input(tab.agent, vec![b'a'; 100_000]).len() - 100_000;
    let count = MOST_BYTES_OF_A_MESSAGE + 4 - beside_the_bytes;
    let message = input(tab.agent, vec![b'a'; count]);
    assert_eq!(message.len(), MOST_BYTES_OF_A_MESSAGE + 4);
    viewer.send_bytes(&message);
    wait_until("every byte", || world.file("read").len() == count);
    let mut other = world.viewer();
    other.send_bytes(&[1, 0, 0, 0, KIND_OF_INPUT]);
    assert_eq!(other.until_it_is_closed(), Some(Reason::MessageMalformed));
}

#[test]
fn a_viewer_that_sent_one_of_each_message_stays_attached() {
    let world = World::named("each");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    viewer.shows(&[tab.agent]);
    viewer.looks_at(Some(tab.number), true);
    viewer.has_room(tab.agent, room(100, 30));
    viewer.until("the new size", |viewer| {
        viewer
            .pictures
            .get(&tab.agent)
            .is_some_and(|picture| picture.size == room(100, 30).size)
    });
    viewer.types(tab.agent, "typed");
    viewer.until_it_shows(tab.agent, "typed");
    let colour = Rgb {
        red: 0,
        green: 0,
        blue: 0,
    };
    viewer.send(&FromViewer::Colours(Colours {
        text: colour,
        background: colour,
    }));
    assert_eq!(viewer.reads_history(tab.agent, (0, 1)).unwrap().len(), 1);
    assert_eq!(viewer.closing, None);
}

#[test]
fn a_program_can_ask_for_the_size_of_its_cells() {
    let world = World::named("cells");
    let mut viewer = world.viewer();
    let probe = env!("CARGO_BIN_EXE_hanji-holder-probe");
    let tab = viewer.opens(&[probe, "size"]);
    viewer.shows(&[tab.agent]);
    viewer.until_it_shows(tab.agent, "80 columns 24 rows 640 by 384 pixels");
}

#[test]
fn a_message_of_another_purpose_changes_nothing_and_closes_its_connection() {
    let world = World::named("other-purpose");
    let mut viewer = world.viewer();
    let file = world.path("secret");
    let tab = viewer.opens_lines(&format!(
        "echo $HANJI_AGENT_SECRET > {file}; printf '{IS_IDLE}'; exec cat"
    ));
    viewer.until_it_reports(tab.agent, Status::Idle);
    let secret = Secret::new(world.file("secret").trim().to_owned());
    let session = FromViewer::Session(Session {
        request: RequestNumber(1),
        secret: secret.clone(),
        session: "s2".to_owned(),
        prompt: None,
    });
    let telling = FromViewer::Tell(Tell {
        request: RequestNumber(1),
        secret: secret.clone(),
        asked: Some("로그인 고치기".to_owned()),
        place: Some("fix-login".to_owned()),
    });
    let report = FromViewer::StartReport(StartReport {
        request: RequestNumber(1),
        secret,
        result: StartResult::Runs,
    });
    world.agent_reports_the_session("secret", "s1");
    let sent_text = sending("s1", "not for the program")(RequestNumber(1));
    world.wait_for_the_file("held/records.json", "\"s1\"");
    let records = world.file("held/records.json");
    for message in [session, telling, report, sent_text] {
        let mut other = world.viewer();
        other.send(&message);
        assert_eq!(other.until_it_is_closed(), Some(Reason::MessageMalformed));
    }
    let mut reporter = world.reporter();
    reporter.send_bytes(&input(tab.agent, b"not for the program".to_vec()));
    assert_eq!(
        reporter.until_it_is_closed(),
        Some(Reason::MessageMalformed)
    );
    viewer.shows(&[tab.agent]);
    viewer.types(tab.agent, "typed");
    viewer.until_it_shows(tab.agent, "typed");
    assert!(!viewer.picture(tab.agent).text().contains("not for"));
    viewer.ping();
    assert_eq!(viewer.tabs, [tab]);
    assert_eq!(world.file("held/records.json"), records);
}

#[test]
fn a_program_outside_sends_two_texts_over_one_connection() {
    let world = World::named("two-texts");
    let mut viewer = world.viewer();
    let session = "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98";
    let agent = Agent::that_says((&world, &mut viewer), session, IS_IDLE);
    let mut program = world.reporter();
    for text in ["a", "b"] {
        assert_eq!(program.ask(sending(session, text)), Outcome::Accepted);
    }
    agent.has_read_only((&world, &mut viewer), "a\rb\r");
}

#[test]
fn a_length_outside_the_limits_closes_its_viewer_alone() {
    let world = World::named("lengths");
    let mut other = world.viewer();
    let before = kilobytes_of(world.holder());
    for length in [u32::MAX, 0] {
        let mut viewer = world.viewer();
        viewer.send_bytes(&length.to_le_bytes());
        assert_eq!(viewer.until_it_is_closed(), Some(Reason::MessageSize));
    }
    other.ping();
    grew_by_less_than_a_gibibyte(world.holder(), &before);
}

#[test]
fn an_unknown_kind_closes_its_viewer_alone() {
    let world = World::named("kinds");
    let mut other = world.viewer();
    let tab = other.opens_lines("exec cat");
    other.shows(&[tab.agent]);
    let mut viewer = world.viewer();
    viewer.send_bytes(&[1, 0, 0, 0, A_KIND_THAT_IS_NONE]);
    assert_eq!(viewer.until_it_is_closed(), Some(Reason::MessageMalformed));
    other.types(tab.agent, "still served");
    other.until_it_shows(tab.agent, "still served");
}

#[test]
fn no_byte_of_a_malformed_input_reaches_the_program() {
    let world = World::named("malformed");
    let mut other = world.viewer();
    let tab = other.opens_lines("exec cat");
    other.shows(&[tab.agent]);
    let whole = input(tab.agent, b"malformed".to_vec());
    let with_length = |body: &[u8]| {
        let length = u32::try_from(body.len()).unwrap().to_le_bytes();
        [&length, body].concat()
    };
    for bytes in [
        with_length(&whole[4..whole.len() - 3]),
        with_length(&[&whole[4..], &[0]].concat()),
    ] {
        let mut viewer = world.viewer();
        viewer.send_bytes(&bytes);
        assert_eq!(viewer.until_it_is_closed(), Some(Reason::MessageMalformed));
    }
    other.types(tab.agent, "well formed");
    other.until_it_shows(tab.agent, "well formed");
    assert_eq!(other.picture(tab.agent).text().trim_end(), "well formed");
}

#[test]
fn a_command_with_too_many_arguments_is_malformed() {
    let world = World::named("arguments");
    let with_arguments = |start, resume| {
        let echo = |count| Command {
            program: "/bin/echo".to_owned(),
            arguments: vec![String::new(); count],
        };
        Opening {
            start: echo(start),
            resume: Some(echo(resume)),
            ..opening(&["/bin/echo"])
        }
    };
    let most = MOST_ARGUMENTS_OF_A_COMMAND;
    for wanted in [with_arguments(most + 1, 0), with_arguments(0, most + 1)] {
        let mut viewer = world.viewer();
        viewer.begins_to_open(wanted);
        assert_eq!(viewer.until_it_is_closed(), Some(Reason::MessageMalformed));
    }
    let mut viewer = world.viewer();
    assert_eq!(viewer.tabs, []);
    let request = viewer.begins_to_open(with_arguments(most, most));
    viewer.tab_of(request);
}

#[test]
fn a_viewer_gets_each_of_the_messages_that_answer_it() {
    let world = World::named("answers");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exit 3");
    viewer.until_it_ended(tab.agent);
    viewer.shows(&[tab.agent]);
    viewer.types(tab.agent, "too late");
    viewer.has_room(tab.agent, room(0, ROOM.size.rows));
    world.holds(crate::plan::RECORDS_FIND_NO_ROOM);
    viewer.changes(TabChange::Name {
        tab: tab.number,
        name: "renamed".to_owned(),
    });
    assert!(viewer.reads_history(tab.agent, (0, 1)).is_ok());
    assert!(viewer.greeting.is_some());
    assert_eq!(viewer.tab(tab.number).name, "renamed");
    assert_eq!(
        viewer.input_refusals,
        [(tab.agent, InputRefusal::NotRunning)]
    );
    assert_eq!(viewer.size_refusals, [tab.agent]);
    assert_ne!(viewer.records, []);
    let closed: &mut Viewer = &mut viewer;
    closed.stream.write_all(&[0; 4]).unwrap();
    assert_eq!(closed.until_it_is_closed(), Some(Reason::MessageSize));
}
