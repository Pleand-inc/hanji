#![cfg(test)]

use std::sync::Barrier;
use std::thread;

use hanji_protocol::answer::{InputRefusal, Outcome, Refusal};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{End, Status};

use crate::agents::{
    ASKS_FOR_MARKS, Agent, IS_IDLE, READS, SAYS_MORE, TITLE_ONCE_IT_IS_READY, marked, report_of,
};
use crate::input::fills_its_input;
use crate::viewer::Viewer;
use crate::world::{World, wait_until};

const PROBE: &str = env!("CARGO_BIN_EXE_hanji-holder-probe");
const BYTES_OF_A_LONG_TEXT: usize = 300_000;
const LETTERS_OF_THE_VIEWER: usize = 1_000;
const LAST_KEY: &str = "\u{4}";
const BYTES_OF_A_PIECE: usize = 64 * 1_024;
const ROOM_FOR_SEVEN_LETTERS_WITH_MARKS_AND_ENTER: usize = 20;
const MORE_THAN_A_TEXT_MAY_HAVE: usize = 1_000_001;

#[test]
fn no_key_and_no_reply_comes_between_a_text_and_its_enter() {
    let world = World::named("text-beside-keys");
    let mut viewer = world.viewer();
    let agent = Agent::that_runs((&world, &mut viewer), "s1", |file| {
        format!(
            "printf '{ASKS_FOR_MARKS}{IS_IDLE}\\033]2;{TITLE_ONCE_IT_IS_READY}\\007'
             exec '{PROBE}' ask-slowly {file}"
        )
    });
    viewer.shows(&[agent.terminal]);
    viewer.until_it_shows(agent.terminal, "ready");
    let mut other = world.viewer();
    other.types(agent.terminal, "b");
    let typing = thread::spawn(move || {
        for _ in 1..LETTERS_OF_THE_VIEWER {
            other.types(agent.terminal, "b");
        }
        other.ping();
        other.input_refusals.len()
    });
    let text = "a".repeat(BYTES_OF_A_LONG_TEXT);
    assert_eq!(world.sends_a_text("s1", &text), Outcome::Accepted);
    assert_eq!(typing.join().unwrap(), 0);
    viewer.types(agent.terminal, LAST_KEY);
    assert_eq!(viewer.until_it_ended(agent.terminal), End::Status(0));
    let read = world.file(&agent.file);
    let whole = marked(&text) + "\r";
    let (before, after) = read.split_once(&whole).unwrap();
    let beside = [before, after].concat();
    assert_eq!(beside.matches('b').count(), LETTERS_OF_THE_VIEWER);
    assert!(beside.contains("\u{1b}["), "the engine replied nothing");
}

#[test]
fn two_texts_that_are_sent_at_once_arrive_one_after_the_other() {
    let world = World::named("two-texts-at-once");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), "s1", &said);
    let texts = ["a", "b"].map(|letter| letter.repeat(BYTES_OF_A_LONG_TEXT));
    let both_are_ready = Barrier::new(2);
    thread::scope(|scope| {
        for text in &texts {
            let (world, both_are_ready) = (&world, &both_are_ready);
            scope.spawn(move || {
                both_are_ready.wait();
                assert_eq!(world.sends_a_text("s1", text), Outcome::Accepted);
            });
        }
    });
    let [first, second] = texts.map(|text| marked(&text) + "\r");
    let length = first.len() + second.len();
    wait_until("both texts", || world.file(&agent.file).len() >= length);
    let read = world.file(&agent.file);
    let orders = [[first.as_str(), &second], [&second, &first]].map(|texts| texts.concat());
    assert!(orders.contains(&read), "{} bytes were read", read.len());
}

fn types_in_pieces(viewer: &mut Viewer, (terminal, count): (TerminalNumber, usize)) {
    let typed = "a".repeat(count);
    for piece in typed.as_bytes().chunks(BYTES_OF_A_PIECE) {
        viewer.types(terminal, std::str::from_utf8(piece).unwrap());
    }
    viewer.ping();
}

#[test]
fn the_marks_and_the_enter_of_a_text_count_among_the_input_that_waits() {
    let world = World::named("full-for-a-text");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let [of_the_full, agent] = ["s1", "s2"]
        .map(|session| Agent::that_says_more_later((&world, &mut viewer), session, (&said, "")));
    let most = fills_its_input(&mut viewer, of_the_full.terminal);
    let given = most - ROOM_FOR_SEVEN_LETTERS_WITH_MARKS_AND_ENTER;
    let refusals_of_the_full = viewer.input_refusals.len();
    types_in_pieces(&mut viewer, (agent.terminal, given));
    assert_eq!(viewer.input_refusals.len(), refusals_of_the_full);
    assert_eq!(
        world.sends_a_text("s2", "eightltr"),
        Outcome::Refused(Refusal::InputFull)
    );
    assert_eq!(world.sends_a_text("s2", "letters"), Outcome::Accepted);
    viewer.types(agent.terminal, "a");
    viewer.ping();
    assert_eq!(
        viewer.input_refusals.split_off(refusals_of_the_full),
        [(agent.terminal, InputRefusal::InputFull)]
    );
    world.holds(SAYS_MORE);
    world.holds(READS);
    let expected = format!("{}{}\r", "a".repeat(given), marked("letters"));
    wait_until("all that waited", || {
        world.file(&agent.file).len() >= expected.len()
    });
    assert_eq!(world.file(&agent.file), expected);
}

#[test]
fn a_text_gets_the_first_refusal_that_applies() {
    let world = World::named("first-refusal");
    let mut viewer = world.viewer();
    let waits = report_of("state=blocked:kind=auth");
    for (session, said) in [("s2", ""), ("s3", waits.as_str()), ("s4", IS_IDLE)] {
        let agent = Agent::that_says_more_later((&world, &mut viewer), session, (said, ""));
        fills_its_input(&mut viewer, agent.terminal);
    }
    let killed = Agent::that_runs((&world, &mut viewer), "s1", |_| {
        format!("printf '{IS_IDLE}\\033]2;{TITLE_ONCE_IT_IS_READY}\\007'; read line; kill -KILL $$")
    });
    viewer.until_it_reports(killed.terminal, Status::Idle);
    viewer.types(killed.terminal, "\n");
    viewer.until_it_ended(killed.terminal);
    let two_lines = "a\nb";
    let too_many_spaces = " ".repeat(MORE_THAN_A_TEXT_MAY_HAVE);
    for (session, text, refusal) in [
        ("s5", too_many_spaces.as_str(), Refusal::TextTooLong),
        ("s5", " ", Refusal::TextEmpty),
        ("s1", two_lines, Refusal::NotRunning),
        ("s2", two_lines, Refusal::StatusMissing),
        ("s3", two_lines, Refusal::AgentBlocked),
        ("s4", two_lines, Refusal::PasteNotMarked),
        ("s4", "a", Refusal::InputFull),
    ] {
        assert_eq!(world.sends_a_text(session, text), Outcome::Refused(refusal));
    }
}
