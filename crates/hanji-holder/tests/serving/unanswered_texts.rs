#![cfg(test)]

use std::fs;
use std::os::unix::net::UnixListener;
use std::thread;
use std::time::Duration;

use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::frame::BYTES_OF_THE_LENGTH;
use hanji_protocol::holder::FromHolder;

use crate::agents::{Agent, IS_IDLE};
use crate::calls_of_send_text::Call;
use crate::in_place_of_the_holder::{InPlaceOfTheHolder, Line};
use crate::newer::{asks_for_a_handover, lies_ready_and_acts, wait_for_the_step};
use crate::world::{HandoverStep, World};

const SESSION: &str = "5f1c7a52-8d0e-4b7e-9a63-2f0d4c1b6e98";
const TEXT: &str = "버튼을 옮겨 줘";
const BYTES_THAT_FIT_INTO_NO_SOCKET: usize = 1_000_000;
const UNTIL_A_LATE_END_OF_THE_INPUT: Duration = Duration::from_secs(4);
const UNTIL_AN_END_THAT_IS_TOO_LATE: Duration = Duration::from_secs(6);
const UNTIL_A_LATE_ANSWER: Duration = Duration::from_secs(2);
const TIME_THAT_A_HOLDER_HAS: Duration = Duration::from_secs(8);

fn place_of_a_holder(name: &str) -> (World, InPlaceOfTheHolder) {
    let world = World::planned(name);
    let place = InPlaceOfTheHolder::of(&world);
    (world, place)
}

fn call_whose_input_ends_late(world: &World) -> Call {
    let mut call = Call::for_the_session(world, SESSION);
    call.gives(TEXT.as_bytes());
    thread::sleep(UNTIL_A_LATE_END_OF_THE_INPUT);
    call.ends_its_input();
    call
}

#[test]
fn an_input_that_does_not_end_within_five_seconds_is_not_sent() {
    let world = World::named("endless-input");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    let [endless, mut too_late] = [(); 2].map(|()| {
        let mut call = Call::for_the_session(&world, SESSION);
        call.gives(b"a");
        call
    });
    let endless = thread::spawn(move || endless.end());
    thread::sleep(UNTIL_AN_END_THAT_IS_TOO_LATE);
    too_late.ends_its_input();
    for ended in [endless.join().unwrap(), too_late.end()] {
        ended.failed_in_time_with("text-not-read");
    }
    agent.has_read_only((&world, &mut viewer), "");
}

#[test]
fn a_late_input_leaves_the_holder_time_for_a_late_answer() {
    let (world, place) = place_of_a_holder("late-input");
    let call = call_whose_input_ends_late(&world);
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    let text = line.reads_a_text();
    thread::sleep(UNTIL_A_LATE_ANSWER);
    line.accepts(&text);
    assert_eq!([text.session.as_str(), &text.text], [SESSION, TEXT]);
    call.end().was_taken_in_silence();
}

#[test]
fn a_holder_has_until_eight_seconds_from_the_start_after_a_late_input() {
    let (world, place) = place_of_a_holder("late-input-no-answer");
    let call = call_whose_input_ends_late(&world);
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    let ended = call.end();
    ended.failed_in_time_with("answer-missing");
    assert!(ended.took >= TIME_THAT_A_HOLDER_HAS, "{:?}", ended.took);
}

#[test]
fn a_holder_that_does_not_answer_the_first_message_gets_no_text() {
    let (world, place) = place_of_a_holder("no-first-answer");
    let call = Call::with_the_text(&world, SESSION, TEXT);
    let mut line = place.takes_a_connection();
    line.next_message_with_its_length().unwrap();
    call.end().failed_in_time_with("holder-not-reached");
    assert_eq!(line.next_message_with_its_length(), None);
}

#[test]
fn a_text_that_a_holder_does_not_answer_has_no_answer() {
    let (world, place) = place_of_a_holder("text-unanswered");
    let call = Call::with_the_text(&world, SESSION, TEXT);
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    line.reads_a_text();
    call.end().failed_in_time_with("answer-missing");
}

#[test]
fn a_text_that_a_holder_does_not_read_has_no_answer() {
    let (world, place) = place_of_a_holder("text-unread");
    let text = "a".repeat(BYTES_THAT_FIT_INTO_NO_SOCKET);
    let call = Call::with_the_text(&world, SESSION, &text);
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    call.end().failed_in_time_with("answer-missing");
}

fn does_not_reach_a_second_holder(name: &str, end_the_first: impl FnOnce(Line)) {
    let (world, place) = place_of_a_holder(name);
    let call = Call::with_the_text(&world, SESSION, TEXT);
    end_the_first(place.takes_a_connection());
    let _silent = place.takes_a_connection();
    call.end().failed_in_time_with("holder-not-reached");
}

#[test]
fn a_silent_second_connection_after_one_without_a_byte_is_no_holder() {
    does_not_reach_a_second_holder("silent-after-nothing", drop);
}

#[test]
fn a_silent_second_connection_after_a_handover_is_no_holder() {
    does_not_reach_a_second_holder("silent-after-a-handover", |mut line| {
        line.answers_the_first_message();
        line.reads_a_text();
        line.closes_with(Reason::HandedOver, 0);
    });
}

#[test]
fn a_socket_that_a_holder_left_behind_is_no_holder() {
    let world = World::planned("socket-left-behind");
    fs::create_dir_all(&world.plan.folder).unwrap();
    drop(UnixListener::bind(world.socket()).unwrap());
    Call::with_the_text(&world, SESSION, TEXT)
        .end()
        .failed_in_time_with("holder-not-reached");
}

fn is_sent_once_over_the_second_connection(name: &str, end_the_first: impl FnOnce(Line)) {
    let (world, place) = place_of_a_holder(name);
    let call = Call::with_the_text(&world, SESSION, TEXT);
    end_the_first(place.takes_a_connection());
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    let text = line.reads_a_text();
    line.accepts(&text);
    call.end().was_taken_in_silence();
    assert_eq!(line.next_message_with_its_length(), None);
    assert!(!place.has_a_further_connection());
}

#[test]
fn a_text_is_sent_once_after_a_connection_that_ended_without_a_byte() {
    is_sent_once_over_the_second_connection("ended-without-a-byte", drop);
}

#[test]
fn a_text_is_sent_once_after_a_handover_before_the_first_answer() {
    is_sent_once_over_the_second_connection("handed-over-unanswered", |mut line| {
        line.next_message_with_its_length().unwrap();
        line.closes_with(Reason::HandedOver, 0);
    });
}

fn is_not_sent_again(name_of_the_world: &str, end_the_first: impl FnOnce(Line), name: &str) {
    let (world, place) = place_of_a_holder(name_of_the_world);
    let call = Call::with_the_text(&world, SESSION, TEXT);
    let mut line = place.takes_a_connection();
    line.answers_the_first_message();
    line.reads_a_text();
    end_the_first(line);
    call.end().failed_with(name);
    assert!(!place.has_a_further_connection());
}

#[test]
fn a_text_that_a_holder_got_before_it_ended_is_not_sent_again() {
    is_not_sent_again("ended-with-the-text", drop, "answer-missing");
}

#[test]
fn a_text_that_a_holder_handled_before_a_handover_is_not_sent_again() {
    let hands_over = |line: Line| line.closes_with(Reason::HandedOver, 1);
    is_not_sent_again("handed-over-with-the-text", hands_over, "answer-missing");
}

#[test]
fn a_text_after_which_the_holder_closes_for_another_reason_is_not_sent_again() {
    let refuses = |line: Line| line.closes_with(Reason::MessageMalformed, 0);
    is_not_sent_again("closed-after-the-text", refuses, "message-malformed");
}

fn passes_the_greeting_on(line: &mut Line, holder: &mut Line) {
    line.passes_a_message_to(holder);
    holder.passes_a_message_to(line);
}

#[test]
fn a_text_that_was_not_taken_up_before_a_handover_reaches_the_program_once() {
    let world = World::named("handover-before-a-text");
    let mut viewer = world.viewer();
    let agent = Agent::that_says((&world, &mut viewer), SESSION, IS_IDLE);
    let (world_of_the_call, place) = place_of_a_holder("between-call-and-holder");
    let call = Call::with_the_text(&world_of_the_call, SESSION, TEXT);

    let mut line = place.takes_a_connection();
    let mut old_version = Line::over(world.connection());
    passes_the_greeting_on(&mut line, &mut old_version);
    let text = line.next_message_with_its_length().unwrap();
    let tried = world.path("tried");
    let waits = format!("until [ -e {tried} ]; do sleep 0.02; done");
    lies_ready_and_acts(&world, &waits, ":");
    let mut asker = asks_for_a_handover(&world);
    wait_for_the_step(&world, &HandoverStep::StateWritten);
    old_version.writes(&text);
    world.holds("tried");
    let last = old_version.passes_a_message_to(&mut line);
    assert_eq!(
        FromHolder::read(&last[BYTES_OF_THE_LENGTH..]).unwrap(),
        FromHolder::Closing(Closing {
            reason: Reason::HandedOver,
            handled_messages: 0,
        })
    );
    assert_eq!(asker.until_it_is_closed(), Some(Reason::HandedOver));

    let mut line = place.takes_a_connection();
    let mut new_version = Line::over(world.connection());
    passes_the_greeting_on(&mut line, &mut new_version);
    line.passes_a_message_to(&mut new_version);
    new_version.passes_a_message_to(&mut line);
    call.end().was_taken_in_silence();
    let mut later = world.viewer();
    agent.has_read_only((&world, &mut later), &format!("{TEXT}\r"));
}
