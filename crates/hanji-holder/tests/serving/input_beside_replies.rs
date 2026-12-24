#![cfg(test)]

use std::fs;
use std::sync::Barrier;
use std::thread;

use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::End;

use crate::viewer::Viewer;
use crate::world::World;

const PROBE: &str = env!("CARGO_BIN_EXE_hanji-holder-probe");
const FILE: &str = "read";
const MESSAGES: usize = 1_000;
const BYTES_OF_A_MESSAGE: usize = 10;
const QUESTIONS: usize = 200;
const BEGIN_OF_A_REPLY: &[u8] = b"\x1b[";
const LENGTH_OF_A_REPLY: usize = 6;

fn message(first: u8, number: usize) -> String {
    let letter = first + u8::try_from(number % 26).unwrap();
    char::from(letter).to_string().repeat(BYTES_OF_A_MESSAGE)
}

fn messages(first: u8) -> Vec<String> {
    (0..MESSAGES).map(|number| message(first, number)).collect()
}

fn program_that_reads(world: &World, viewer: &mut Viewer, mode: &[&str]) -> TerminalNumber {
    let file = world.path(FILE);
    let words = [&[PROBE], mode, &[file.as_str()]].concat();
    let agent = viewer.opens(&words).agent;
    viewer.shows(&[agent]);
    viewer.until_it_shows(agent, "ready");
    agent
}

fn read_by_the_program(world: &World, (viewer, agent): (&mut Viewer, TerminalNumber)) -> Vec<u8> {
    assert_eq!(viewer.until_it_ended(agent), End::Status(0));
    fs::read(world.base.join(FILE)).unwrap()
}

fn is_a_reply(bytes: &[u8]) -> bool {
    bytes.len() == LENGTH_OF_A_REPLY && bytes.starts_with(BEGIN_OF_A_REPLY) && bytes.ends_with(b"R")
}

fn replies_and_messages_in(read: &[u8]) -> (usize, Vec<String>) {
    let mut rest = read;
    let mut replies = 0;
    let mut messages = Vec::new();
    while !rest.is_empty() {
        if rest.starts_with(BEGIN_OF_A_REPLY) {
            let (reply, after) = rest.split_at(LENGTH_OF_A_REPLY);
            assert!(is_a_reply(reply), "{reply:?}");
            replies += 1;
            rest = after;
        } else {
            let (message, after) = rest.split_at(BYTES_OF_A_MESSAGE);
            messages.push(String::from_utf8(message.to_vec()).unwrap());
            rest = after;
        }
    }
    (replies, messages)
}

#[test]
fn the_reply_of_the_engine_is_read_between_the_keys_of_two_viewers() {
    let world = World::named("turns");
    let mut first = world.viewer();
    let mut second = world.viewer();
    let agent = program_that_reads(&world, &mut first, &["turns"]);
    first.types(agent, "a");
    world.wait_for_the_file(FILE, "R");
    second.types(agent, "b");
    let read = read_by_the_program(&world, (&mut first, agent));
    let (last, before) = read.split_last().unwrap();
    let (key, reply) = before.split_first().unwrap();
    assert_eq!([*key, *last], *b"ab");
    assert!(is_a_reply(reply), "{reply:?}");
}

#[test]
fn what_two_viewers_type_at_once_stays_whole_and_in_the_order_of_each() {
    let world = World::named("at-once");
    let mut first = world.viewer();
    let second = world.viewer();
    let total = (2 * MESSAGES * BYTES_OF_A_MESSAGE).to_string();
    let agent = program_that_reads(&world, &mut first, &["slowly", &total]);
    let both_are_ready = Barrier::new(2);
    thread::scope(|scope| {
        for (mut viewer, letter) in [(world.viewer(), b'a'), (second, b'A')] {
            let both_are_ready = &both_are_ready;
            scope.spawn(move || {
                both_are_ready.wait();
                for message in messages(letter) {
                    viewer.types(agent, &message);
                }
                viewer.ping();
                assert_eq!(viewer.input_refusals, []);
            });
        }
    });
    let read = read_by_the_program(&world, (&mut first, agent));
    let (_, read) = replies_and_messages_in(&read);
    assert_eq!(read.len(), 2 * MESSAGES);
    let of_the_first = |message: &String| message.starts_with(|key: char| key.is_lowercase());
    let (of_the_first, of_the_second): (Vec<_>, Vec<_>) = read.into_iter().partition(of_the_first);
    assert_eq!(of_the_first, messages(b'a'));
    assert_eq!(of_the_second, messages(b'A'));
}

#[test]
fn the_replies_of_the_engine_and_what_a_viewer_types_stay_whole_beside_each_other() {
    let world = World::named("replies");
    let mut viewer = world.viewer();
    let questions = QUESTIONS.to_string();
    let typed = (MESSAGES * BYTES_OF_A_MESSAGE).to_string();
    let agent = program_that_reads(&world, &mut viewer, &["ask", &questions, &typed]);
    for message in messages(b'a') {
        viewer.types(agent, &message);
    }
    let read = read_by_the_program(&world, (&mut viewer, agent));
    let (replies, read) = replies_and_messages_in(&read);
    assert_eq!(replies, QUESTIONS);
    assert_eq!(read, messages(b'a'));
}
