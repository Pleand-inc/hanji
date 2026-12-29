#![cfg(test)]

use std::fs;
use std::io::Write;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::closing::Reason;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::tabs::Opening;
use hanji_protocol::terminal::Status;

use crate::agents::{
    ASKS_FOR_MARKS, Agent, IS_IDLE, READS, SAYS_MORE, TITLE_ONCE_IT_IS_READY,
    lines_that_begin_by_saying, marked, report_of,
};
use crate::newer::a_new_version_takes_over;
use crate::viewer::{Viewer, command, opening};
use crate::world::{World, sending};

const SHELL_GOES_ON: &str = "shell-goes-on";
const TEXT: &str = "버튼을 옮겨 줘";
const MOST_BYTES_OF_A_TEXT: usize = 1_000_000;
const BYTES_OF_MORE_THAN_A_MESSAGE: usize = 1_048_577;
const THEIR_COUNT_ON_THE_WIRE: [u8; 3] = [0x81, 0x80, 0x40];

const fn refused(refusal: Refusal) -> Outcome {
    Outcome::Refused(refusal)
}

fn reach_as(name: &str, expected: &[(&str, &str, String)]) {
    let world = World::named(name);
    let mut viewer = world.viewer();
    for (number, (said, text, read)) in expected.iter().enumerate() {
        let said = format!("{said}{IS_IDLE}");
        let agent = Agent::that_says((&world, &mut viewer), &format!("s{number}"), &said);
        assert_eq!(world.sends_a_text(&agent.session, text), Outcome::Accepted);
        agent.has_read_only((&world, &mut viewer), read);
    }
}

#[test]
fn a_text_is_marked_only_for_a_program_that_asked_for_marks_and_enter_follows() {
    reach_as(
        "forms-of-a-text",
        &[
            (ASKS_FOR_MARKS, TEXT, marked(TEXT) + "\r"),
            ("", TEXT, format!("{TEXT}\r")),
        ],
    );
}

#[test]
fn enter_is_a_sequence_only_while_the_screen_in_use_wants_every_key_as_one() {
    let marks_and = |flags: &str| format!("{ASKS_FOR_MARKS}{flags}");
    let [every_key, keys_told_apart, flags_of_the_other_screen] =
        ["\\033[>10u", "\\033[>1u", "\\033[=8u\\033[?1049h"].map(marks_and);
    reach_as(
        "forms-of-enter",
        &[
            (&every_key, "a", marked("a") + "\u{1b}[13u"),
            (&keys_told_apart, "a", marked("a") + "\r"),
            (&flags_of_the_other_screen, "a", marked("a") + "\r"),
        ],
    );
}

#[test]
fn a_text_loses_its_control_characters_but_its_tabs() {
    reach_as(
        "control-characters",
        &[
            (
                ASKS_FOR_MARKS,
                "a\u{1b}[201~\u{9b}\u{7f}\u{3}b",
                marked("a[201~b") + "\r",
            ),
            (ASKS_FOR_MARKS, "a\tb", marked("a\tb") + "\r"),
            ("", "a\u{3}\u{1b}\u{7f}\u{9b}\tb", "a\tb\r".to_owned()),
        ],
    );
}

#[test]
fn the_line_ends_within_a_text_become_line_feeds_and_those_at_its_end_are_taken_off() {
    reach_as(
        "line-ends",
        &[
            (ASKS_FOR_MARKS, "a\r\nb\nc\rd", marked("a\nb\nc\nd") + "\r"),
            (ASKS_FOR_MARKS, "a\n\nb\n\r\n\r", marked("a\n\nb") + "\r"),
            (ASKS_FOR_MARKS, "a\n\n\0", marked("a") + "\r"),
            ("", "버튼을 옮겨 줘\n", format!("{TEXT}\r")),
        ],
    );
}

#[test]
fn one_line_with_a_line_end_at_its_end_reaches_a_program_without_marks() {
    let world = World::named("one-line");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    for text in ["ls\n", "ls\r", "ls\r\n"] {
        assert_eq!(world.sends_a_text("s1", text), Outcome::Accepted);
    }
    agent.has_read_only((&world, &mut viewer), "ls\rls\rls\r");
}

#[test]
fn several_lines_are_refused_for_a_program_that_asks_for_no_marks() {
    let world = World::named("several-lines");
    let mut viewer = world.viewer();
    let asks_no_longer = format!("{ASKS_FOR_MARKS}\\033[?2004l{IS_IDLE}");
    for (session, said) in [("s1", IS_IDLE), ("s2", &asks_no_longer)] {
        let agent = Agent::that_says((&world, &mut viewer), session, said);
        for text in ["ls\npwd", "ls\rpwd", "ls\r\npwd"] {
            assert_eq!(
                world.sends_a_text(session, text),
                refused(Refusal::PasteNotMarked)
            );
        }
        agent.has_read_only((&world, &mut viewer), "");
    }
}

#[test]
fn a_text_follows_what_a_person_typed_without_an_enter() {
    let world = World::named("begun-input");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), "s1", &said);
    viewer.types(agent.terminal, "테스트를");
    viewer.ping();
    assert_eq!(world.sends_a_text("s1", TEXT), Outcome::Accepted);
    let expected = format!("테스트를{}\r", marked(TEXT));
    agent.has_read_only((&world, &mut viewer), &expected);
}

#[test]
fn a_text_that_holds_nothing_is_refused() {
    let world = World::named("empty-texts");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    for text in ["", "\n", "   \t", "\u{3}\u{1b}"] {
        assert_eq!(
            world.sends_a_text("s1", text),
            refused(Refusal::TextEmpty),
            "{text:?}"
        );
    }
    agent.has_read_only((&world, &mut viewer), "");
}

fn message_with_a_text_larger_than_a_message() -> Vec<u8> {
    let without_a_text = sending("s1", "")(RequestNumber(1)).to_bytes().unwrap();
    let (_, before_the_text) = without_a_text[4..].split_last().unwrap();
    let body = [
        before_the_text,
        &THEIR_COUNT_ON_THE_WIRE,
        &vec![b'a'; BYTES_OF_MORE_THAN_A_MESSAGE],
    ]
    .concat();
    let length = u32::try_from(body.len()).unwrap().to_le_bytes();
    [length.as_slice(), &body].concat()
}

#[test]
fn a_text_of_a_million_bytes_is_taken_whole_and_a_larger_one_not_at_all() {
    let world = World::named("largest-text");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), "s1", &said);
    let one_byte_more = "a".repeat(MOST_BYTES_OF_A_TEXT + 1);
    assert_eq!(
        world.sends_a_text("s1", &one_byte_more),
        refused(Refusal::TextTooLong)
    );
    let mut reporter = world.reporter();
    reporter
        .stream
        .write_all(&message_with_a_text_larger_than_a_message())
        .unwrap_or_default();
    assert_eq!(reporter.until_it_is_closed(), Some(Reason::MessageSize));
    let largest = "b".repeat(MOST_BYTES_OF_A_TEXT);
    assert_eq!(world.sends_a_text("s1", &largest), Outcome::Accepted);
    agent.has_read_only((&world, &mut viewer), &(marked(&largest) + "\r"));
}

#[test]
fn a_text_for_the_conversation_before_is_refused_and_one_for_the_present_is_taken() {
    let (before, present, of_no_tab) = (
        "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98",
        "c2b9e0d4-31a7-4f58-8c16-7de05a94b3f1",
        "0e6d3b18-94fc-4a25-b7d1-68c2f5a0e937",
    );
    let world = World::named("another-conversation");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), before, IS_IDLE);
    world.agent_reports_the_session(&format!("secret-of-{before}"), present);
    for session in [of_no_tab, before] {
        assert_eq!(
            world.sends_a_text(session, "for another"),
            refused(Refusal::SessionUnknown)
        );
    }
    assert_eq!(world.sends_a_text(present, "now"), Outcome::Accepted);
    agent.has_read_only((&world, &mut viewer), "now\r");
}

#[test]
fn a_text_goes_to_the_program_of_the_tab_that_reported_the_session_last() {
    let world = World::named("another-tab");
    let mut viewer = world.viewer();
    let first = Agent::that_says((&world, &mut viewer), "s1", IS_IDLE);
    let second = Agent::that_says((&world, &mut viewer), "s2", IS_IDLE);
    world.agent_reports_the_session("secret-of-s2", "s1");
    assert_eq!(world.sends_a_text("s1", "ls"), Outcome::Accepted);
    second.has_read_only((&world, &mut viewer), "ls\r");
    first.has_read_only((&world, &mut viewer), "");
}

#[test]
fn a_session_that_was_reported_before_a_handover_gets_a_text_after_it() {
    let world = World::named("text-after-a-handover");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), "s1", &said);
    a_new_version_takes_over(&world);
    assert_eq!(world.sends_a_text("s1", "ls"), Outcome::Accepted);
    let mut later = world.viewer();
    agent.has_read_only((&world, &mut later), &(marked("ls") + "\r"));
}

fn opens_an_agent_that_is_killed(world: &World, viewer: &mut Viewer) -> Agent {
    let killed = format!(
        "echo $HANJI_AGENT_SECRET > {}; read line; kill -KILL $$",
        world.path("secret")
    );
    let resumed = format!(
        "{}; exec cat > {}",
        lines_that_begin_by_saying(IS_IDLE),
        world.path("read")
    );
    let request = viewer.begins_to_open(Opening {
        resume: Some(command(&["/bin/sh", "-c", &resumed, "{session}"])),
        ..opening(&["/bin/sh", "-c", &killed])
    });
    let agent = Agent {
        terminal: viewer.tab_of(request).agent,
        session: "s1".to_owned(),
        file: "read".to_owned(),
    };
    world.agent_reports_the_session("secret", "s1");
    viewer.types(agent.terminal, "\n");
    viewer.until_it_ended(agent.terminal);
    agent
}

#[test]
fn a_text_for_an_agent_that_does_not_run_starts_nothing_and_does_not_wait_for_it() {
    let mut world = World::named("does-not-run");
    let waits_for_the_test = format!(
        "until [ -e {} ]; do sleep 0.02; done\n",
        world.path(SHELL_GOES_ON)
    );
    fs::write(world.home().join(".zshrc"), waits_for_the_test).unwrap();
    world.holds(SHELL_GOES_ON);
    let mut viewer = world.viewer();
    let agent = opens_an_agent_that_is_killed(&world, &mut viewer);
    assert_eq!(
        world.sends_a_text("s1", "for the one that ended"),
        refused(Refusal::NotRunning)
    );
    world.start_again();
    let mut viewer = world.viewer();
    assert_eq!(
        world.sends_a_text("s1", "for the one that is off"),
        refused(Refusal::NotRunning)
    );
    assert_eq!(world.programs_that_ran().len(), 1);
    world.holds_no_more(SHELL_GOES_ON);
    let request = viewer.begins_to_start(agent.terminal);
    viewer.ping();
    assert_eq!(
        world.sends_a_text("s1", "for the one that starts"),
        refused(Refusal::NotRunning)
    );
    world.holds(SHELL_GOES_ON);
    assert_eq!(viewer.outcome_of(request), Outcome::Accepted);
    agent.until_its_title_is(&mut viewer, TITLE_ONCE_IT_IS_READY);
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn a_text_that_a_status_refused_does_not_wait_for_the_next_one() {
    let world = World::named("next-status");
    let mut viewer = world.viewer();
    let waits = report_of("state=blocked:kind=permission");
    let agents = [
        ("s1", "", Refusal::StatusMissing),
        ("s2", waits.as_str(), Refusal::AgentBlocked),
    ]
    .map(|(session, said, refusal)| {
        let agent = Agent::that_says_more_later((&world, &mut viewer), session, (said, IS_IDLE));
        assert_eq!(world.sends_a_text(session, "ls"), refused(refusal));
        agent
    });
    world.holds(SAYS_MORE);
    for agent in &agents {
        viewer.until_it_reports(agent.terminal, Status::Idle);
    }
    world.holds(READS);
    for agent in &agents {
        agent.has_read_only((&world, &mut viewer), "");
    }
}

#[test]
fn a_text_that_was_taken_reaches_a_program_that_begins_to_wait_before_it_reads() {
    let world = World::named("begins-to-wait");
    let mut viewer = world.viewer();
    let waits = report_of("state=blocked:kind=question");
    let agent = Agent::that_says_more_later((&world, &mut viewer), "s1", (IS_IDLE, waits.as_str()));
    assert_eq!(world.sends_a_text("s1", "ls"), Outcome::Accepted);
    world.holds(SAYS_MORE);
    viewer.until_it_reports(agent.terminal, Status::Blocked);
    world.holds(READS);
    agent.has_read_only((&world, &mut viewer), "ls\r");
}
