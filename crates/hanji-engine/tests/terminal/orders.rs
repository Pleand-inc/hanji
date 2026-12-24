#![cfg(test)]

use std::{array, mem, thread};

use hanji_engine::terminal::{Numbering, Place, ReadScreen, ScreenInUse, Size, Terminal};

use crate::history::text_of;
use crate::reading::terminal_of;

const COUNT_OF_CHANGES: usize = 6;
const THREADS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Change {
    WritesTheFirstRow,
    WritesTheSecondRow,
    Scrolls,
    SwitchesTheScreen,
    ChangesTheSize,
    BeginsAPicture,
    EndsThePicture,
}

const EVERY_CHANGE: [Change; 7] = [
    Change::WritesTheFirstRow,
    Change::WritesTheSecondRow,
    Change::Scrolls,
    Change::SwitchesTheScreen,
    Change::ChangesTheSize,
    Change::BeginsAPicture,
    Change::EndsThePicture,
];

type Changes = [Change; COUNT_OF_CHANGES];

fn changes_numbered(number: usize) -> Changes {
    let mut left = number;
    array::from_fn(|_| {
        let change = EVERY_CHANGE[left % EVERY_CHANGE.len()];
        left /= EVERY_CHANGE.len();
        change
    })
}

fn has_an_end_that_ends_nothing(changes: Changes) -> bool {
    let mut is_held = false;
    changes.iter().any(|change| {
        let was_held = is_held;
        match change {
            Change::BeginsAPicture => is_held = true,
            Change::ChangesTheSize | Change::EndsThePicture => is_held = false,
            Change::WritesTheFirstRow
            | Change::WritesTheSecondRow
            | Change::Scrolls
            | Change::SwitchesTheScreen => {}
        }
        *change == Change::EndsThePicture && !was_held
    })
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Shown {
    screen: ScreenInUse,
    columns: u16,
    numbering: Numbering,
    first_row: Option<u64>,
    cursor: Place,
    rows: Vec<String>,
}

impl Shown {
    fn put_over(&mut self, read: &ReadScreen) {
        let mut rows = mem::take(&mut self.rows);
        rows.resize(usize::from(read.size.rows), String::new());
        for row in &read.rows {
            rows[usize::from(row.place)] = text_of(&row.row);
        }
        *self = Self {
            screen: read.screen_in_use,
            columns: read.size.columns,
            numbering: read.numbering,
            first_row: read.number_of_the_first_row,
            cursor: read.cursor,
            rows,
        };
    }
}

fn state_without_pictures(terminal: &Terminal) -> Shown {
    let mut state = Shown::default();
    state.put_over(&terminal.read_the_screen(None).unwrap());
    state.rows = (0..terminal.size().rows)
        .map(|row| text_of(terminal.row(row).unwrap()))
        .collect();
    state
}

#[derive(Debug)]
enum Step {
    Bytes(String),
    Size(Size),
}

#[derive(Debug)]
struct Order {
    changes: Changes,
    steps: Vec<Step>,
    states_that_reads_stand_for: Vec<Shown>,
}

fn step_of(change: Change, letter: char, terminal: &Terminal) -> Step {
    Step::Bytes(match change {
        Change::WritesTheFirstRow => format!("\x1B[1;1H{letter}"),
        Change::WritesTheSecondRow => format!("\x1B[2;1H{letter}"),
        Change::Scrolls => "\x1B[S".to_owned(),
        Change::SwitchesTheScreen => match terminal.screen_in_use() {
            ScreenInUse::Main => "\x1B[?1049h".to_owned(),
            ScreenInUse::Alternate => "\x1B[?1049l".to_owned(),
        },
        Change::ChangesTheSize => {
            let Size { columns, rows } = terminal.size();
            return Step::Size(Size {
                columns: 5 - columns,
                rows,
            });
        }
        Change::BeginsAPicture => "\x1B[?2026h".to_owned(),
        Change::EndsThePicture => "\x1B[?2026l".to_owned(),
    })
}

fn order_of(changes: Changes) -> Order {
    let mut without_pictures = terminal_of(2, 2);
    let mut held = None;
    let mut steps = Vec::new();
    let mut states = vec![state_without_pictures(&without_pictures)];
    for (change, letter) in changes.into_iter().zip('a'..) {
        let step = step_of(change, letter, &without_pictures);
        match (&step, change) {
            (_, Change::BeginsAPicture | Change::EndsThePicture) => {}
            (Step::Bytes(bytes), _) => without_pictures.take(bytes.as_bytes()),
            (Step::Size(size), _) => without_pictures.change_the_size(*size).unwrap(),
        }
        let present = state_without_pictures(&without_pictures);
        match change {
            Change::BeginsAPicture => {
                held.get_or_insert_with(|| present.clone());
            }
            Change::ChangesTheSize | Change::EndsThePicture => held = None,
            Change::WritesTheFirstRow
            | Change::WritesTheSecondRow
            | Change::Scrolls
            | Change::SwitchesTheScreen => {}
        }
        states.push(held.clone().unwrap_or(present));
        steps.push(step);
    }
    Order {
        changes,
        steps,
        states_that_reads_stand_for: states,
    }
}

#[derive(Clone, Default)]
struct Caller {
    number: Option<u64>,
    shown: Shown,
}

impl Caller {
    fn read(&mut self, terminal: &Terminal) {
        let read = terminal.read_the_screen(self.number).unwrap();
        self.shown.put_over(&read);
        self.number = Some(read.number);
    }

    fn that_reads(terminal: &Terminal) -> Self {
        let mut caller = Self::default();
        caller.read(terminal);
        caller
    }
}

fn check_the_reads(order: &Order, is_read_after: impl Fn(usize) -> bool) {
    let mut terminal = terminal_of(2, 2);
    let mut bytes = String::new();
    let mut earlier: Vec<Caller> = Vec::new();
    for (count, state) in order.states_that_reads_stand_for.iter().enumerate() {
        match count.checked_sub(1).map(|index| &order.steps[index]) {
            Some(Step::Bytes(more)) => bytes.push_str(more),
            Some(Step::Size(size)) => {
                terminal.take(mem::take(&mut bytes).as_bytes());
                terminal.change_the_size(*size).unwrap();
            }
            None => {}
        }
        if !is_read_after(count) {
            continue;
        }
        terminal.take(mem::take(&mut bytes).as_bytes());
        for before in &earlier {
            let mut caller = before.clone();
            caller.read(&terminal);
            assert_eq!(caller.shown, *state, "{:?}, {count}", order.changes);
            assert!(caller.number >= before.number, "{:?}", order.changes);
        }
        let caller = Caller::that_reads(&terminal);
        assert_eq!(caller.shown, *state, "{:?}, {count}", order.changes);
        earlier.push(caller);
    }
}

fn check_every_place_of_a_read_in(changes: Changes) {
    let order = order_of(changes);
    check_the_reads(&order, |_| true);
    for place in 0..COUNT_OF_CHANGES {
        check_the_reads(&order, |count| count == place || count == COUNT_OF_CHANGES);
    }
}

#[test]
fn no_order_of_changes_and_reads_shows_a_wrong_screen() {
    let count_of_orders = (0..COUNT_OF_CHANGES).fold(1, |count, _| count * EVERY_CHANGE.len());
    thread::scope(|scope| {
        for first in 0..THREADS {
            scope.spawn(move || {
                for number in (first..count_of_orders).step_by(THREADS) {
                    let changes = changes_numbered(number);
                    if !has_an_end_that_ends_nothing(changes) {
                        check_every_place_of_a_read_in(changes);
                    }
                }
            });
        }
    });
}

#[test]
fn two_callers_that_share_one_number_miss_rows() {
    let mut terminal = terminal_of(2, 2);
    let mut first = Caller::that_reads(&terminal);
    let mut second = first.clone();
    let mut second_with_the_number_of_the_first = first.clone();
    terminal.take(b"x");
    first.read(&terminal);
    second_with_the_number_of_the_first.number = first.number;
    second_with_the_number_of_the_first.read(&terminal);
    assert_ne!(second_with_the_number_of_the_first.shown, first.shown);
    second.read(&terminal);
    assert_eq!(second.shown, first.shown);
}

#[test]
fn a_number_that_does_not_tell_the_beginning_of_a_picture_from_what_follows_misses_rows() {
    let mut terminal = terminal_of(2, 2);
    terminal.take(b"\x1B[?2026hx");
    let mut caller = Caller::that_reads(&terminal);
    let mut with_the_number_of_what_follows = caller.clone();
    with_the_number_of_what_follows.number = caller.number.map(|number| number + 1);
    terminal.take(b"\x1B[?2026l");
    with_the_number_of_what_follows.read(&terminal);
    let present = Caller::that_reads(&terminal);
    assert_ne!(with_the_number_of_what_follows.shown, present.shown);
    caller.read(&terminal);
    assert_eq!(caller.shown, present.shown);
}
