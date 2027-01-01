#![cfg(test)]

use std::ops::{Range, RangeInclusive};
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::told::Button;
use winsafe::GetDoubleClickTime;

use super::colors::ColorsOfTheWindow;
use super::person::{CMD, CMD_AND_SHIFT, Person};
use super::picture::{Picture, Rgb};
use super::places::point_on_the_tab;
use crate::buttons::click;
use crate::keyboard::ENTER;
use crate::strokes::strike;

const E: u16 = 0x12;
const R: u16 = 0x13;
const ESCAPE: u16 = 0x01;
const COLUMNS_OF_THE_NAME: RangeInclusive<usize> = 36..=230;
const HEIGHTS_OF_THE_FIRST_NAME: RangeInclusive<usize> = 64..=75;
const HEIGHTS_UNDER_THE_FIRST_NAME: RangeInclusive<usize> = 77..=79;
const COLUMNS_OF_THE_FIRST_SYLLABLE: RangeInclusive<usize> = 37..=46;
const COLUMNS_BELOW_THE_FIRST_TAB: Range<usize> = 36..160;
const HEIGHTS_BELOW_THE_FIRST_TAB: Range<usize> = 108..208;
const NARROWEST_NAME: usize = 10;
const MORE_THAN_A_DOUBLE_CLICK: Duration = Duration::from_millis(200);
const START_AND_END_OF_A_CENTRED_NAME: usize = 36 + 225;
const LIST_WITH_CENTRED_NAMES: &str = "
(define-command 'name-in-korean
  (lambda () (name-tab (get (view) :selected) \"결제\")))
(bind-key \"cmd+e\" 'name-in-korean)
(define-part :agent-list
  (lambda (view)
    (column
      (row :height 48)
      (scroll :padding 15
        (map (lambda (tab)
               (row :height 20
                 (row :width 21)
                 (text :grow 1 :name-of (get tab :id) :text-align :center (get tab :name))))
             (get view :tabs))))))";

fn place_of_the_cursor_in_the_first_name(picture: &Picture) -> Option<usize> {
    let text = ColorsOfTheWindow::of(picture)?.text;
    COLUMNS_OF_THE_NAME.into_iter().find(|x| {
        let mut heights = HEIGHTS_OF_THE_FIRST_NAME;
        heights.all(|y| picture.at(*x, y) == text)
    })
}

fn has_a_selected_part_in_the_first_name(picture: &Picture) -> bool {
    ColorsOfTheWindow::of(picture).is_some_and(|colors| {
        let mut heights = HEIGHTS_OF_THE_FIRST_NAME;
        heights.any(|y| {
            let mut columns = COLUMNS_OF_THE_NAME;
            columns.any(|x| picture.at(x, y) == colors.selection)
        })
    })
}

pub fn has_a_line_under_the_start_of_the_first_name(picture: &Picture) -> bool {
    HEIGHTS_UNDER_THE_FIRST_NAME.into_iter().any(|y| {
        let ground = picture.at(*COLUMNS_OF_THE_NAME.end(), y);
        let mut columns = COLUMNS_OF_THE_FIRST_SYLLABLE;
        columns.all(|x| picture.at(x, y) != ground)
    })
}

pub fn part_below_the_first_tab(picture: &Picture) -> Vec<Vec<Rgb>> {
    picture.part(COLUMNS_BELOW_THE_FIRST_TAB, HEIGHTS_BELOW_THE_FIRST_TAB)
}

fn is_a_field_with_its_whole_name_selected(picture: &Picture) -> bool {
    place_of_the_cursor_in_the_first_name(picture).is_some()
        && has_a_selected_part_in_the_first_name(picture)
}

fn is_a_field_with_a_typed_name_and_the_cursor_behind_it(picture: &Picture) -> bool {
    let start = *COLUMNS_OF_THE_NAME.start();
    place_of_the_cursor_in_the_first_name(picture)
        .is_some_and(|cursor| cursor > start + NARROWEST_NAME)
        && !has_a_selected_part_in_the_first_name(picture)
}

pub fn opens_the_field_of_the_name(person: &Person) {
    person.strikes_with(CMD_AND_SHIFT, R);
    person.until_the_window_shows(
        "the field of the name",
        is_a_field_with_its_whole_name_selected,
    );
}

#[test]
fn the_key_that_renames_a_tab_shows_the_typed_name_in_a_field_with_its_cursor() {
    let mut person = Person::at_the_keyboard("name-of-a-tab");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    for name in ["one", "two"] {
        opens_the_field_of_the_name(&person);
        person.types(name);
        person.until_the_window_shows(
            "the typed name in the field",
            is_a_field_with_a_typed_name_and_the_cursor_behind_it,
        );
        person.strikes(|| strike(ENTER));
        tab.until_its_name_is(name);
    }
    tab.until_it_shows_a_prompt();
}

fn columns_of_the_first_name(picture: &Picture) -> Option<(usize, usize)> {
    let ground = ColorsOfTheWindow::of(picture)?.list;
    let mut columns = COLUMNS_OF_THE_NAME.filter(|x| {
        let mut heights = HEIGHTS_OF_THE_FIRST_NAME;
        heights.any(|y| picture.at(*x, y) != ground)
    });
    let first = columns.next()?;
    Some((first, columns.next_back().unwrap_or(first)))
}

fn has_its_first_name_in_the_middle(picture: &Picture) -> bool {
    columns_of_the_first_name(picture).is_some_and(|(first, last)| {
        first > *COLUMNS_OF_THE_NAME.start() + NARROWEST_NAME
            && (first + last + 1).abs_diff(START_AND_END_OF_A_CENTRED_NAME) <= 2
    })
}

#[test]
fn the_field_over_a_centred_name_begins_at_the_left_and_the_name_is_centred_again_after_escape() {
    let mut person = Person::at_the_keyboard("field-over-a-centred-name");
    person.stage.configures("init.scm", LIST_WITH_CENTRED_NAMES);
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.strikes_with(CMD, E);
    tab.until_its_name_is("결제");
    person.until_the_window_shows("a centred name", has_its_first_name_in_the_middle);

    opens_the_field_of_the_name(&person);
    person.until_the_window_shows("a field that begins at the left", |picture| {
        columns_of_the_first_name(picture)
            .is_some_and(|(first, _)| first == *COLUMNS_OF_THE_NAME.start())
    });

    person.strikes(|| strike(ESCAPE));
    person.until_the_window_shows("the centred name again", has_its_first_name_in_the_middle);
}

#[test]
fn two_presses_on_a_tab_open_the_field_of_its_name_within_the_time_of_a_double_click_alone() {
    let mut person = Person::at_the_keyboard("two-presses-on-a-tab");
    let [mut first, _] = person.opens_hanji_with_two_tabs();
    let longest = Duration::from_millis(GetDoubleClickTime().into());

    person.points_at(point_on_the_tab(0));
    click(Button::Left);
    thread::sleep(longest + MORE_THAN_A_DOUBLE_CLICK);
    click(Button::Left);
    person.until_the_shown_tab_is(0);
    person.types("typed");
    first.until_the_row_of_the_prompt("typed", |row| row.ends_with(">typed"));

    thread::sleep(longest + MORE_THAN_A_DOUBLE_CLICK);
    click(Button::Left);
    click(Button::Left);
    person.until_the_window_shows(
        "the field of the name",
        is_a_field_with_its_whole_name_selected,
    );
    person.types("two");
    person.strikes(|| strike(ENTER));
    first.until_its_name_is("two");
}
