#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use hanji_protocol::numbers::Size;
use hanji_protocol::terminal::End;

use super::person::Person;
use super::tab::Tab;
use crate::keyboard::{A, C, CONTROL, ENTER, LEFT_ARROW, down, strike_with, up};
use crate::strokes::{strike, strike_the_extended};

const BACKSPACE: u16 = 0x0E;
const TIME_OF_A_HELD_KEY: Duration = Duration::from_secs(2);
const TIME_BETWEEN_TWO_REPEATS: Duration = Duration::from_millis(33);
const TIME_TO_READ_THAT_THE_PROGRAM_ENDED: Duration = Duration::from_secs(1);
const MOST_PRINTS_UNTIL_A_NEW_SIZE_ARRIVED: usize = 10;

fn size_that_the_program_prints(person: &Person, tab: &mut Tab, name: &str) -> Size {
    for print in 0..MOST_PRINTS_UNTIL_A_NEW_SIZE_ARRIVED {
        let mark = format!("{name}-{print}");
        person.types_the_line(&format!("cls & mode con & echo {mark}-%OS%"));
        tab.until_it_has_the_line(&format!("{mark}-Windows_NT"));
        let printed = Size {
            columns: tab.number_after("Columns:"),
            rows: tab.number_after("Lines:"),
        };
        if printed == tab.size() {
            return printed;
        }
    }
    panic!("the program did not print {:?}", tab.size());
}

#[test]
fn a_command_that_is_typed_in_the_window_runs() {
    let mut person = Person::at_the_keyboard("typed-command");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.types_the_line("echo typed-in-the-window");

    tab.until_it_has_the_line("typed-in-the-window");
}

#[test]
fn the_left_arrow_and_backspace_edit_the_line_of_the_prompt() {
    let mut person = Person::at_the_keyboard("edited-line");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.types("abc");
    person.strikes(|| strike_the_extended(LEFT_ARROW));
    person.strikes(|| strike_the_extended(LEFT_ARROW));
    person.types("X");
    tab.until_the_row_of_the_prompt("X behind a", |row| row.ends_with(">aXbc"));
    person.strikes(|| strike(BACKSPACE));

    tab.until_the_row_of_the_prompt("abc without X", |row| row.ends_with(">abc"));
}

#[test]
fn control_with_c_ends_a_ping_and_the_prompt_is_shown_again() {
    let mut person = Person::at_the_keyboard("control-with-c");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line("ping -4 -t localhost");
    tab.until_it_shows("127.0.0.1");

    person.strikes(|| strike_with(CONTROL, C));

    tab.until_it_shows_a_prompt();
}

#[test]
fn a_key_that_is_held_gives_its_letter_again_and_again() {
    let mut person = Person::at_the_keyboard("held-key");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    let begun = Instant::now();
    while begun.elapsed() < TIME_OF_A_HELD_KEY {
        person.strikes(|| down(A));
        thread::sleep(TIME_BETWEEN_TWO_REPEATS);
    }
    up(A);

    tab.until_the_row_of_the_prompt("more than one a", |row| {
        row.split_once('>')
            .is_some_and(|(_, typed)| typed.len() > 1 && typed.chars().all(|letter| letter == 'a'))
    });
}

#[test]
fn a_window_of_another_size_gives_the_program_other_columns_and_rows() {
    let mut person = Person::at_the_keyboard("window-of-another-size");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.gives_the_window(800, 600);
    let first = size_that_the_program_prints(&person, &mut tab, "first");

    person.gives_the_window(1_000, 420);
    tab.until_it_has_another_size_than(first);
    let second = size_that_the_program_prints(&person, &mut tab, "second");
    assert!(second.columns > first.columns, "{first:?} {second:?}");
    assert!(second.rows < first.rows, "{first:?} {second:?}");

    person.gives_the_window(700, 680);
    tab.until_it_has_another_size_than(second);
    let third = size_that_the_program_prints(&person, &mut tab, "third");
    assert!(third.columns < second.columns, "{second:?} {third:?}");
    assert!(third.rows > second.rows, "{second:?} {third:?}");
}

#[test]
fn enter_in_a_tab_whose_shell_ended_starts_a_new_shell() {
    let mut person = Person::at_the_keyboard("ended-tab");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line("set kept-by=the-first-shell");
    person.types_the_line("exit");
    assert_eq!(tab.until_it_ended(), End::Status(0));
    thread::sleep(TIME_TO_READ_THAT_THE_PROGRAM_ENDED);

    person.strikes(|| strike(ENTER));

    tab.until_it_runs_again();
    tab.until_it_shows_a_prompt();
    person.types_the_line("echo %kept-by%");
    tab.until_it_has_the_line("%kept-by%");
}
