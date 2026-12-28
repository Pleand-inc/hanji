#![cfg(test)]

use std::ops::Range;
use std::thread;
use std::time::Duration;

use hanji_configuration::pipe::told::Button;
use winsafe::GetDoubleClickTime;

use super::colors::ColorsOfTheWindow;
use super::person::Person;
use super::places::Cells;
use crate::buttons::click;
use crate::keyboard::{HeldDown, SHIFT};

const LINE: &str = "select these words";
const SELECT_THESE: Range<usize> = 0..12;
const THESE: Range<usize> = 7..12;
const WHOLE_LINE: Range<usize> = 0..18;
const MORE_THAN_A_DOUBLE_CLICK: Duration = Duration::from_millis(200);

fn opens_a_tab_with_the_line(person: &mut Person) -> Cells {
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line(&format!("echo {LINE}"));
    tab.until_it_has_the_line(LINE);
    tab.cells_of_the_line(LINE)
}

fn until_the_selection_is(person: &Person, (line, selected): (&Cells, Range<usize>)) {
    let selected: Vec<usize> = selected.collect();
    person.until_the_window_shows("the selected cells", |picture| {
        ColorsOfTheWindow::of(picture)
            .is_some_and(|colors| line.places_on(picture, colors.selection) == selected)
    });
}

#[test]
fn a_drag_over_a_line_selects_its_cells() {
    let mut person = Person::at_the_keyboard("drag-over-a-line");
    let line = opens_a_tab_with_the_line(&mut person);

    person.drags(line.left_of_the_first(), line.right_of_the_last());

    until_the_selection_is(&person, (&line, WHOLE_LINE));
}

#[test]
fn a_press_with_shift_held_takes_the_selection_to_its_place() {
    let mut person = Person::at_the_keyboard("press-with-shift");
    let line = opens_a_tab_with_the_line(&mut person);
    let first_words = line.part(SELECT_THESE);
    person.drags(
        first_words.left_of_the_first(),
        first_words.right_of_the_last(),
    );
    until_the_selection_is(&person, (&line, SELECT_THESE));

    person.points_at(line.right_of_the_last());
    let held = HeldDown::from_now_on(SHIFT);
    click(Button::Left);
    drop(held);

    until_the_selection_is(&person, (&line, WHOLE_LINE));
}

#[test]
fn two_presses_select_a_word_also_a_pixel_apart_and_three_select_the_line() {
    let mut person = Person::at_the_keyboard("two-and-three-presses");
    let line = opens_a_tab_with_the_line(&mut person);
    let (x, y) = line.part(THESE).part(2..3).left_of_the_first();
    let more_than_a_double_click =
        Duration::from_millis(GetDoubleClickTime().into()) + MORE_THAN_A_DOUBLE_CLICK;

    person.points_at((x, y));
    click(Button::Left);
    click(Button::Left);
    until_the_selection_is(&person, (&line, THESE));

    thread::sleep(more_than_a_double_click);
    click(Button::Left);
    until_the_selection_is(&person, (&line, 0..0));

    thread::sleep(more_than_a_double_click);
    for _ in 0..3 {
        click(Button::Left);
    }
    until_the_selection_is(&person, (&line, WHOLE_LINE));

    thread::sleep(more_than_a_double_click);
    click(Button::Left);
    person.points_at((x + 1, y));
    click(Button::Left);
    until_the_selection_is(&person, (&line, THESE));
}
