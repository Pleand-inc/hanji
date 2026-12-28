#![cfg(test)]

use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::told::Button;

use super::colors::ColorsOfTheWindow;
use super::other_window::OtherWindow;
use super::person::{Person, bring_to_the_front};
use super::picture::Picture;
use super::places::{Cells, color_of_the_tab, is_the_shown_tab, point_on_the_tab};
use super::program::{is_ready, line_that_runs_it_in_a_tab};
use crate::buttons::click;
use crate::stage::wait_until;

const BESIDE_THE_WINDOW: (i32, i32) = (1_010, 300);
const TIME_TO_ACT_ON_THE_MOUSE: Duration = Duration::from_millis(500);

fn is_under_the_pointer(picture: &Picture, place: usize) -> bool {
    ColorsOfTheWindow::of(picture)
        .is_some_and(|colors| color_of_the_tab(picture, place) == colors.tab_under_the_pointer)
}

fn is_at_rest(picture: &Picture, place: usize) -> bool {
    ColorsOfTheWindow::of(picture)
        .is_some_and(|colors| color_of_the_tab(picture, place) == colors.list)
}

#[test]
fn a_press_on_the_row_of_a_tab_shows_it() {
    let mut person = Person::at_the_keyboard("press-on-a-tab");
    let [mut first, _] = person.opens_hanji_with_two_tabs();

    person.points_at(point_on_the_tab(0));
    click(Button::Left);

    person.until_the_shown_tab_is(0);
    person.types_the_line("echo typed-after-the-press");
    first.until_it_has_the_line("typed-after-the-press");
}

#[test]
fn the_program_that_asked_for_the_mouse_gets_each_button_with_its_cell() {
    let mut person = Person::at_the_keyboard("three-buttons");
    let line = line_that_runs_it_in_a_tab();
    person.stage.configures("hanjirc", &line);
    let mut tab = person.opens_hanji();
    tab.until_the_row_of_the_prompt("a program that reads", is_ready);
    person.picture_at_rest();
    let cell = Cells {
        row: 20,
        columns: 10..11,
    };

    person.points_at(cell.left_of_the_first());
    for button in [Button::Left, Button::Middle, Button::Right] {
        click(button);
    }

    for (number, end) in [(0, 'M'), (0, 'm'), (1, 'M'), (1, 'm'), (2, 'M'), (2, 'm')] {
        tab.until_it_has_the_line(&format!("<27>[<{number};11;21{end}"));
    }
}

#[test]
fn a_press_that_makes_the_window_active_shows_no_other_tab() {
    let mut person = Person::at_the_keyboard("press-that-activates");
    let [_, mut second] = person.opens_hanji_with_two_tabs();
    let other = OtherWindow::in_front();

    person.points_at(point_on_the_tab(0));
    click(Button::Left);

    wait_until("the window of hanji.exe in front", || {
        person.is_at_the_window()
    });
    thread::sleep(TIME_TO_ACT_ON_THE_MOUSE);
    assert!(is_the_shown_tab(&person.picture(), 1));
    person.types_the_line("echo typed-after-the-press");
    second.until_it_has_the_line("typed-after-the-press");
    drop(other);
}

#[test]
fn a_tab_has_its_colour_for_the_pointer_while_it_is_there_and_the_window_is_active() {
    let mut person = Person::at_the_keyboard("pointer-over-a-tab");
    person.opens_hanji_with_two_tabs();

    person.points_at(point_on_the_tab(0));
    person.until_the_window_shows("a tab under the pointer", |picture| {
        is_under_the_pointer(picture, 0)
    });
    person.points_at(BESIDE_THE_WINDOW);
    person.until_the_window_shows("a tab without the pointer", |picture| {
        is_at_rest(picture, 0)
    });

    let other = OtherWindow::in_front();
    person.points_at(point_on_the_tab(0));
    thread::sleep(TIME_TO_ACT_ON_THE_MOUSE);
    assert!(is_at_rest(&person.picture(), 0));

    bring_to_the_front(person.process_of_the_window());
    person.points_at(BESIDE_THE_WINDOW);
    person.points_at(point_on_the_tab(0));
    person.until_the_window_shows("a tab under the pointer again", |picture| {
        is_under_the_pointer(picture, 0)
    });
    drop(other);
}
