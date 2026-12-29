#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::agents::{ASKS_FOR_MARKS, Agent, IS_IDLE, READS, SAYS_MORE, marked};
use crate::calls_of_send_text::Call;
use crate::viewer::Viewer;
use crate::world::{World, wait_until};

const SESSION: &str = "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98";
const OTHER_SESSION: &str = "c2b9e0d4-31a7-4f58-8c16-7de05a94b3f1";
const SESSION_OF_NO_TAB: &str = "0e6d3b18-94fc-4a25-b7d1-68c2f5a0e937";
const TEXT: &str = "버튼을 왼쪽으로 옮겨 줘";
const MOST_BYTES_OF_A_TEXT: usize = 1_000_000;
const LETTERS_OF_THREE_BYTES_THAT_ARE_TOO_MANY: usize = 333_334;
const THREE_MEBIBYTES: usize = 3 * 1024 * 1024;
const LETTERS_OF_A_LONG_SESSION: usize = 200_000;
const BETWEEN_TWO_PIECES: Duration = Duration::from_secs(1);

fn sends(world: &World, session: &str, text: &str) {
    Call::with_the_text(world, session, text)
        .end()
        .was_taken_in_silence();
}

fn fails_to_send(world: &World, (session, text): (&str, &str), name: &str) {
    Call::with_the_text(world, session, text)
        .end()
        .failed_with(name);
}

#[test]
fn a_program_outside_reaches_the_agent_of_the_session_alone_while_no_viewer_is_attached() {
    let world = World::named("sent-from-outside");
    let mut viewer = world.viewer();
    let [agent, other] = [SESSION, OTHER_SESSION]
        .map(|session| Agent::that_says((&world, &mut viewer), session, IS_IDLE));
    drop(viewer);
    world.wait_for_the_log("a viewer that left", |line| line.kind == "viewer-left");
    sends(&world, SESSION, TEXT);
    let mut later = world.viewer();
    agent.has_read_only((&world, &mut later), &format!("{TEXT}\r"));
    other.has_read_only((&world, &mut later), "");
}

fn touches_in_the_drawer(world: &World, viewer: &mut Viewer, file: &str) {
    let drawer = viewer.tabs[0].drawer.unwrap();
    viewer.types(drawer, &format!("touch {}\r", world.path(file)));
    wait_until("a command in the drawer", || world.base.join(file).exists());
}

#[test]
fn a_text_goes_to_the_agent_and_not_to_the_drawer_in_which_a_person_typed() {
    let world = World::named("sent-beside-a-drawer");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    viewer.opens_a_drawer_in(viewer.tabs[0].number);
    touches_in_the_drawer(&world, &mut viewer, "typed-before");
    let text = format!("touch {}", world.path("sent"));
    sends(&world, SESSION, &text);
    touches_in_the_drawer(&world, &mut viewer, "typed-after");
    agent.has_read_only((&world, &mut viewer), &format!("{text}\r"));
    assert!(!world.base.join("sent").exists());
}

#[test]
fn the_command_ends_before_an_agent_reads_that_gets_the_text_later() {
    let world = World::named("sent-before-it-reads");
    let mut viewer = world.viewer();
    let agent = Agent::that_says_more_later((&world, &mut viewer), SESSION, (IS_IDLE, ""));
    sends(&world, SESSION, TEXT);
    assert_eq!(world.file(&agent.file), "");
    world.holds(SAYS_MORE);
    world.holds(READS);
    agent.has_read_only((&world, &mut viewer), &format!("{TEXT}\r"));
}

#[test]
fn an_input_in_two_pieces_is_one_text() {
    let world = World::named("sent-in-pieces");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), SESSION, &said);
    let mut call = Call::for_the_session(&world, SESSION);
    call.gives("버튼을".as_bytes());
    thread::sleep(BETWEEN_TWO_PIECES);
    call.gives(" 옮겨 줘".as_bytes());
    call.ends_its_input();
    call.end().was_taken_in_silence();
    let expected = marked("버튼을 옮겨 줘") + "\r";
    agent.has_read_only((&world, &mut viewer), &expected);
}

#[test]
fn a_session_of_another_computer_is_unknown() {
    let [here, elsewhere] = ["sent-here", "session-elsewhere"].map(World::named);
    let mut viewer = elsewhere.viewer();
    let agent = Agent::that_says((&elsewhere, &mut viewer), SESSION, IS_IDLE);
    fails_to_send(&here, (SESSION, TEXT), "session-unknown");
    agent.has_read_only((&elsewhere, &mut viewer), "");
}

#[test]
fn a_call_without_a_session_names_the_option_and_sends_nothing() {
    let world = World::named("sent-for-nobody");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    for words in [&[][..], &["--session"]] {
        let mut call = Call::with_words(&world, words);
        call.gives(TEXT.as_bytes());
        call.ends_its_input();
        call.end().failed_and_named("--session");
    }
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn a_refusal_of_the_holder_is_the_last_word_of_the_command() {
    let world = World::named("sent-and-refused");
    fails_to_send(&world, (SESSION_OF_NO_TAB, TEXT), "session-unknown");
}

#[test]
fn a_command_without_a_holder_reaches_none() {
    let world = World::planned("sent-to-no-holder");
    fails_to_send(&world, (SESSION, TEXT), "holder-not-reached");
}

#[test]
fn an_input_that_is_not_utf_8_is_no_text() {
    let world = World::named("sent-no-text");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    let mut call = Call::for_the_session(&world, SESSION);
    call.gives(b"a\xFFb");
    call.ends_its_input();
    call.end().failed_with("text-not-read");
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn a_holder_that_knows_no_sent_text_has_no_common_version() {
    let mut world = World::planned("sent-to-before");
    world.plan.highest_version = 2;
    world.start();
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    fails_to_send(&world, (SESSION, TEXT), "version-not-common");
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn the_output_of_echo_is_a_text_with_one_enter() {
    let world = World::named("sent-by-echo");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    sends(&world, SESSION, &format!("{TEXT}\n"));
    agent.has_read_only((&world, &mut viewer), &format!("{TEXT}\r"));
}

#[test]
fn a_text_of_a_million_bytes_is_sent_whole_and_a_larger_one_not_at_all() {
    let world = World::named("sent-largest");
    let mut viewer = world.viewer();
    let said = format!("{ASKS_FOR_MARKS}{IS_IDLE}");
    let agent = Agent::that_says((&world, &mut viewer), SESSION, &said);
    let largest = "a".repeat(MOST_BYTES_OF_A_TEXT);
    for larger in [
        "a".repeat(MOST_BYTES_OF_A_TEXT + 1),
        "a".repeat(THREE_MEBIBYTES),
        "한".repeat(LETTERS_OF_THREE_BYTES_THAT_ARE_TOO_MANY),
        format!("{largest}\n"),
    ] {
        fails_to_send(&world, (SESSION, &larger), "text-too-long");
    }
    sends(&world, SESSION, &largest);
    agent.has_read_only((&world, &mut viewer), &(marked(&largest) + "\r"));
}

#[test]
fn the_command_refuses_a_larger_text_while_no_holder_runs() {
    let world = World::planned("largest-to-no-holder");
    let larger = "a".repeat(MOST_BYTES_OF_A_TEXT + 1);
    fails_to_send(&world, (SESSION, &larger), "text-too-long");
}

#[test]
fn an_input_that_holds_nothing_is_refused_and_brings_no_enter() {
    let world = World::named("sent-nothing");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    for text in ["", "\n", "   \t", "\u{3}\u{1b}"] {
        fails_to_send(&world, (SESSION, text), "text-empty");
    }
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn the_command_answers_for_a_session_of_another_form_without_a_holder() {
    let world = World::planned("session-of-another-form");
    let long = "a".repeat(LETTERS_OF_A_LONG_SESSION);
    for session in ["--continue", "", &long] {
        fails_to_send(&world, (session, "a"), "session-unknown");
    }
}

#[test]
fn a_faulty_text_is_refused_before_a_session_of_another_form() {
    let world = World::planned("order-of-the-command");
    let too_many_spaces = " ".repeat(MOST_BYTES_OF_A_TEXT + 1);
    for (text, name) in [
        (too_many_spaces.as_str(), "text-too-long"),
        (" ", "text-empty"),
        ("a", "session-unknown"),
    ] {
        fails_to_send(&world, ("--continue", text), name);
    }
}
