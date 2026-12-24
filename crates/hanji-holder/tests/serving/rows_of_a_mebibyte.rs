#![cfg(test)]

use std::ops::RangeInclusive;
use std::os::fd::AsRawFd;

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::frame::{BYTES_OF_THE_LENGTH, length_in};
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Numbering, RequestNumber, Room, TerminalNumber};
use hanji_protocol::screen::ScreenInUse;
use hanji_protocol::viewer::ReadHistory;
use nix::sys::socket::{MsgFlags, recv};

use crate::connections::reading_of;
use crate::plan::NO_MEMORY_FOR_A_SCREEN;
use crate::viewer::{Viewer, room, text_of};
use crate::world::World;

const MOST_BYTES_THAT_WAIT: usize = 2 * 1_024 * 1_024;
const SMALLEST_LARGE_MESSAGE: usize = 64 * 1_024;
const COLUMNS: u16 = 1_000;
const COLUMNS_OF_A_NUMBER: usize = 4;
const ROWS: u64 = 8;
const LARGE: Room = room(COLUMNS, 8);
const NARROWER: Room = room(COLUMNS - 1, 8);
const TO_THE_ALTERNATE_SCREEN: &str = "\\033[?1049h";
const PRINTS_THREE_MORE: &str = "for (; n < before + 3; n++) { printf \"\\r\\n\"; row(n) }";
const MAKES_EVERY_ROW_SHORT: &str =
    "for (n = 1; n <= 8; n++) printf \"\\033[%d;1H\\033[Kshort %d\", n, n";

fn lines_that_draw_rows(before: (&str, u64), after_a_line: &str) -> String {
    let (begins_with, count) = before;
    format!(
        "stty -echo
         exec awk -v before={count} 'function row(n, text, c) {{
             text = sprintf(\"%04d\", n)
             for (c = 0; c < {COLUMNS}; c++)
                 printf \"\\033]8;id=%d;http://h/%d/%s\\033\\\\%s\", c, c, pad, substr(text, c % 4 + 1, 1)
             printf \"\\033]8;;\\033\\\\\"
         }}
         BEGIN {{
             pad = sprintf(\"%01020d\", 0)
             printf \"{begins_with}\"
             for (n = 0; n < before; n++) {{ if (n > 0) printf \"\\r\\n\"; row(n) }}
             fflush()
             getline
             {after_a_line}
             fflush()
             while (getline > 0) {{ }}
         }}'"
    )
}

fn text_of_the_row(number: u64) -> String {
    format!("{number:04}").repeat(usize::from(COLUMNS) / COLUMNS_OF_A_NUMBER)
}

fn number_told_by(text: &str) -> u64 {
    let number = text.get(..COLUMNS_OF_A_NUMBER).unwrap().parse().unwrap();
    assert!(text == text_of_the_row(number), "{text}");
    number
}

fn rows_of_the_picture(viewer: &Viewer, terminal: TerminalNumber) -> Vec<u64> {
    let rows = &viewer.picture(terminal).rows;
    rows.iter().map(|text| number_told_by(text)).collect()
}

fn viewer_that_shows(world: &World, asked: (&str, u64)) -> (Viewer, TerminalNumber) {
    let (lines, last) = asked;
    let mut viewer = world.viewer();
    let agent = viewer.opens_lines_in(LARGE, lines).agent;
    viewer.shows_in(LARGE, &[agent]);
    viewer.until_it_shows(agent, &text_of_the_row(last));
    viewer.ping();
    (viewer, agent)
}

fn length_of_the_next_message(viewer: &Viewer) -> usize {
    let mut length = [0; BYTES_OF_THE_LENGTH];
    let stays = MsgFlags::MSG_PEEK | MsgFlags::MSG_WAITALL;
    let count = recv(viewer.stream.as_raw_fd(), &mut length, stays);
    assert_eq!(count, Ok(BYTES_OF_THE_LENGTH));
    length_in(length).unwrap()
}

fn viewer_that_begins_to_show(world: &World, agent: TerminalNumber) -> Viewer {
    let mut viewer = world.viewer();
    viewer.shows_in(LARGE, &[agent]);
    while length_of_the_next_message(&viewer) < SMALLEST_LARGE_MESSAGE {
        assert!(viewer.takes_a_message());
    }
    viewer
}

fn until_the_screen_ends(viewer: &mut Viewer, agent: TerminalNumber) {
    viewer.until("the end of a screen", |viewer| {
        viewer
            .screens_of(agent)
            .last()
            .is_some_and(|screen| !screen.more_follows)
    });
}

fn until_the_first_screen_ends(viewer: &mut Viewer, agent: TerminalNumber) {
    until_the_screen_ends(viewer, agent);
    let parts = viewer.screens_of(agent);
    assert!(parts.iter().all(|part| part.sequence == parts[0].sequence));
}

fn at_most_2_mib_were_made(viewer: &Viewer, is_one: impl Fn(&FromHolder) -> bool) {
    let made = viewer
        .got
        .iter()
        .filter(|message| is_one(message))
        .map(|message| message.to_bytes().unwrap().len())
        .sum::<usize>();
    assert!(made > MOST_BYTES_THAT_WAIT / 4, "{made} bytes were made");
    assert!(made <= MOST_BYTES_THAT_WAIT, "{made} bytes were made");
}

fn begins_to_read(viewer: &mut Viewer, asked: (TerminalNumber, Numbering)) -> RequestNumber {
    let (terminal, numbering) = asked;
    viewer.begins_to_read(ReadHistory {
        numbering,
        ..reading_of(terminal, 1_000)
    })
}

fn each_with_its_own_number(rows: RangeInclusive<u64>) -> Vec<(u64, u64)> {
    rows.map(|number| (number, number)).collect()
}

fn rows_that_got_short_were_made_once_there_was_room(world: &World, begins_with: &str) {
    let lines = lines_that_draw_rows((begins_with, ROWS), MAKES_EVERY_ROW_SHORT);
    let (mut other, agent) = viewer_that_shows(world, (&lines, ROWS - 1));
    let mut silent = viewer_that_begins_to_show(world, agent);
    other.types(agent, "\n");
    other.until_it_shows(agent, "short 8");
    silent.until_it_shows(agent, "short 8");
    silent.ping();
    assert_eq!(silent.picture(agent).rows, other.picture(agent).rows);
    at_most_2_mib_were_made(&silent, |message| matches!(message, FromHolder::Screen(_)));
}

#[test]
fn a_screen_of_which_a_part_waits_goes_on_with_the_rows_of_its_numbers() {
    let world = World::named("large-rows-of-a-screen");
    let lines = lines_that_draw_rows(("", ROWS), PRINTS_THREE_MORE);
    let (mut other, agent) = viewer_that_shows(&world, (&lines, ROWS - 1));
    let mut slow = viewer_that_begins_to_show(&world, agent);
    other.types(agent, "\n");
    other.until_it_shows(agent, &text_of_the_row(10));
    until_the_first_screen_ends(&mut slow, agent);
    let mut rows = Vec::new();
    for part in slow.screens_of(agent) {
        let ScreenInUse::Main {
            number_of_the_first_row,
            ..
        } = part.in_use
        else {
            panic!("the screen is not the main one")
        };
        rows.extend(part.rows.iter().map(|changed| {
            (
                number_of_the_first_row + u64::from(changed.place),
                number_told_by(&text_of(&changed.row)),
            )
        }));
    }
    assert_eq!(rows, each_with_its_own_number(0..=7));
    slow.until_it_shows(agent, &text_of_the_row(10));
    slow.ping();
    assert_eq!(
        rows_of_the_picture(&slow, agent),
        (3..=10).collect::<Vec<_>>()
    );
}

#[test]
fn rows_of_the_main_screen_that_do_not_fit_are_made_as_they_are_once_there_is_room() {
    let world = World::named("bytes-of-the-main-screen");
    rows_that_got_short_were_made_once_there_was_room(&world, "");
}

#[test]
fn rows_of_the_alternate_screen_that_do_not_fit_are_made_as_they_are_once_there_is_room() {
    let world = World::named("bytes-of-the-alternate-screen");
    rows_that_got_short_were_made_once_there_was_room(&world, TO_THE_ALTERNATE_SCREEN);
}

#[test]
fn a_screen_whose_rows_got_other_numbers_while_a_part_waited_ends_and_the_present_one_comes() {
    let world = World::named("other-numbers");
    let lines = lines_that_draw_rows(("", ROWS), "");
    let (mut other, agent) = viewer_that_shows(&world, (&lines, ROWS - 1));
    let mut slow = viewer_that_begins_to_show(&world, agent);
    other.has_room(agent, NARROWER);
    other.until_its_size_is(agent, NARROWER.size);
    until_the_screen_ends(&mut other, agent);
    until_the_first_screen_ends(&mut slow, agent);
    let first = slow.screens_of(agent)[0].numbering;
    assert_ne!(first, other.picture(agent).numbering);
    slow.until_its_size_is(agent, NARROWER.size);
    until_the_screen_ends(&mut slow, agent);
    assert_eq!(slow.picture(agent), other.picture(agent));
}

#[test]
fn rows_that_got_no_memory_while_a_part_waited_come_when_there_is_memory() {
    let world = World::named("no-memory-for-a-rest");
    let lines = lines_that_draw_rows(("", ROWS), "");
    let (_other, agent) = viewer_that_shows(&world, (&lines, ROWS - 1));
    let mut slow = viewer_that_begins_to_show(&world, agent);
    world.holds(NO_MEMORY_FOR_A_SCREEN);
    until_the_first_screen_ends(&mut slow, agent);
    assert_eq!(slow.picture(agent).rows.last().unwrap(), "");
    world.holds_no_more(NO_MEMORY_FOR_A_SCREEN);
    slow.until_it_shows(agent, &text_of_the_row(ROWS - 1));
    assert_eq!(
        rows_of_the_picture(&slow, agent),
        (0..=7).collect::<Vec<_>>()
    );
}

#[test]
fn a_history_of_more_than_2_mib_comes_whole_in_one_answer() {
    let world = World::named("large-rows-of-a-history");
    let lines = lines_that_draw_rows(("", 2 * ROWS), "");
    let (mut viewer, agent) = viewer_that_shows(&world, (&lines, 2 * ROWS - 1));
    let numbering = viewer.picture(agent).numbering;
    let request = begins_to_read(&mut viewer, (agent, numbering));
    let parts = viewer.history_of(request).unwrap();
    assert!(parts.iter().all(|part| part.number_of_the_oldest_row == 0));
    let rows = parts.iter().flat_map(|part| {
        (part.number_of_the_first_row..)
            .zip(part.rows.iter().map(|row| number_told_by(&text_of(row))))
    });
    assert_eq!(rows.collect::<Vec<_>>(), each_with_its_own_number(0..=7));
    viewer.ping();
}

#[test]
fn a_history_whose_rows_got_other_numbers_while_a_part_waited_ends_with_a_refusal() {
    let world = World::named("bytes-of-a-large-history");
    let lines = lines_that_draw_rows(("", 2 * ROWS), "");
    let (mut other, agent) = viewer_that_shows(&world, (&lines, 2 * ROWS - 1));
    let numbering = other.picture(agent).numbering;
    let mut silent = world.viewer();
    let request = begins_to_read(&mut silent, (agent, numbering));
    world.viewer().ping();
    other.has_room(agent, NARROWER);
    other.until_its_size_is(agent, NARROWER.size);
    let present = other.picture(agent).numbering;
    assert_eq!(
        silent.outcome_of(request),
        Outcome::Refused(Refusal::HistoryChanged(present))
    );
    at_most_2_mib_were_made(&silent, |message| matches!(message, FromHolder::History(_)));
    silent.ping();
}
