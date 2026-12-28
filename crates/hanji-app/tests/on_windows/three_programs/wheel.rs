#![cfg(test)]

use super::person::{CMD, Person};
use super::picture::Rgb;
use super::places::{
    Cells, is_the_shown_tab, lowest_place_of_the_shown_tab, point_on_the_tab, rows_of_text,
};
use super::tab::Tab;
use crate::stage::answer_of_powershell;
use crate::turns_of_the_wheel::turn_the_wheel;

const DIGIT_1: u16 = 0x02;
const NOTCH_AWAY_FROM_THE_PERSON: i32 = 120;
const PRINTS_200_LINES: &str = "for /L %i in (1,1,200) do @echo line-%i";
const ROWS_THAT_ARE_COMPARED: usize = 20;
const TABS: usize = 8;

fn prints_200_lines(person: &Person, tab: &mut Tab) {
    person.types_the_line(PRINTS_200_LINES);
    tab.until_it_has_the_line("line-200");
    tab.until_it_shows_a_prompt();
}

fn rows_that_windows_scrolls_for_a_notch() -> usize {
    let told = answer_of_powershell(
        "Add-Type -AssemblyName System.Windows.Forms; \
         [System.Windows.Forms.SystemInformation]::MouseWheelScrollLines",
    );
    told.parse().unwrap()
}

fn first_rows_at_rest(person: &Person) -> Vec<Vec<Rgb>> {
    rows_of_text(&person.picture_at_rest(), 0..ROWS_THAT_ARE_COMPARED)
}

fn the_rows_of_a_notch_come_down_after_the_turns(name: &str, turns: &[i32]) {
    let mut person = Person::at_the_keyboard(name);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    prints_200_lines(&person, &mut tab);
    let middle = Cells {
        row: 10,
        columns: 20..21,
    };
    person.points_at(middle.left_of_the_first());
    let first_rows = first_rows_at_rest(&person);

    for turn in turns {
        let before_the_turn = first_rows_at_rest(&person);
        turn_the_wheel(*turn);
        person.until_the_window_shows("other rows after a turn of the wheel", |picture| {
            rows_of_text(picture, 0..ROWS_THAT_ARE_COMPARED) != before_the_turn
        });
    }

    let turned = rows_that_windows_scrolls_for_a_notch();
    person.until_the_window_shows("the rows of a notch lower", |picture| {
        rows_of_text(picture, turned..turned + ROWS_THAT_ARE_COMPARED) == first_rows
    });
}

#[test]
fn a_notch_away_from_the_person_shows_the_lines_that_windows_scrolls_above_the_first() {
    the_rows_of_a_notch_come_down_after_the_turns("one-notch", &[NOTCH_AWAY_FROM_THE_PERSON]);
}

#[test]
fn two_halves_of_a_notch_show_as_many_lines_as_a_whole_one() {
    let half = NOTCH_AWAY_FROM_THE_PERSON / 2;
    the_rows_of_a_notch_come_down_after_the_turns("halves-of-a-notch", &[half, half]);
}

#[test]
fn a_notch_over_a_list_that_has_no_room_for_its_tabs_moves_the_list_alone() {
    let mut person = Person::at_the_keyboard("wheel-over-the-list");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    prints_200_lines(&person, &mut tab);
    for place in 1..TABS {
        person.opens_a_tab(place);
    }
    person.strikes_with(CMD, DIGIT_1);
    person.until_the_shown_tab_is(0);
    person.gives_the_window(1_000, 400);
    person.points_at(point_on_the_tab(2));
    let before = person.picture_at_rest();
    assert!(is_the_shown_tab(&before, 0));

    turn_the_wheel(-NOTCH_AWAY_FROM_THE_PERSON);

    person.until_the_window_shows("later rows of the list", |picture| {
        lowest_place_of_the_shown_tab(picture) < lowest_place_of_the_shown_tab(&before)
    });
    let after = person.picture_at_rest();
    let [rows_before, rows_after] =
        [before, after].map(|picture| rows_of_text(&picture, 0..ROWS_THAT_ARE_COMPARED));
    let is_the_terminal_as_before = rows_after == rows_before;
    assert!(is_the_terminal_as_before);
}
