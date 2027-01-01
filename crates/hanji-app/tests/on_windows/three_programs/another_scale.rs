#![cfg(test)]

use hanji_configuration::pipe::told::Button;

use super::colors::ColorsOfTheWindow;
use super::person::Person;
use super::places::point_on_the_tab;
use crate::buttons::click;
use crate::message_of_a_scale::send_a_scale_of_150_percent_to;
use crate::stage::wait_until;

const WIDTH_THAT_THE_SCREEN_HOLDS_AT_150_PERCENT: i32 = 620;
const HEIGHT_THAT_THE_SCREEN_HOLDS_AT_150_PERCENT: i32 = 420;
const PLACE_IN_THE_LIST: usize = 150;
const HEIGHT_OVER_THE_NAME_OF_THE_FIRST_TAB: usize = 89;

fn gives_a_width_and_height_for_150_percent(person: &Person) {
    person.gives_the_window(
        WIDTH_THAT_THE_SCREEN_HOLDS_AT_150_PERCENT,
        HEIGHT_THAT_THE_SCREEN_HOLDS_AT_150_PERCENT,
    );
}

fn until_the_window_is_at_150_percent(person: &Person) {
    let (width, height) = person.width_and_height_of_the_picture();
    send_a_scale_of_150_percent_to(person.process_of_the_window());
    let is_one_and_a_half = |before: i32, after: i32| (after * 2 - before * 3).abs() <= 1;
    wait_until("one and a half times the pixels each way", || {
        let (wider, higher) = person.width_and_height_of_the_picture();
        is_one_and_a_half(width, wider) && is_one_and_a_half(height, higher)
    });
}

#[test]
fn a_press_on_a_tab_at_150_percent_shows_it() {
    let mut person = Person::at_the_keyboard("press-at-150-percent");
    let [mut first, _] = person.opens_hanji_with_two_tabs();
    gives_a_width_and_height_for_150_percent(&person);
    until_the_window_is_at_150_percent(&person);

    let (x, y) = point_on_the_tab(0);
    person.points_at((x * 3 / 2, y * 3 / 2));
    click(Button::Left);

    person.until_the_window_shows("the first tab at 150%", |picture| {
        let color = picture.at(PLACE_IN_THE_LIST, HEIGHT_OVER_THE_NAME_OF_THE_FIRST_TAB);
        ColorsOfTheWindow::of(picture).is_some_and(|colors| color == colors.shown_tab)
    });
    person.types_the_line("echo typed-at-150-percent");
    first.until_it_has_the_line("typed-at-150-percent");
}

#[test]
fn a_tab_keeps_its_columns_when_the_scale_becomes_150_percent() {
    let mut person = Person::at_the_keyboard("columns-at-150-percent");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.types_the_line("echo typed-before");
    tab.until_it_has_the_line("typed-before");
    let at_first = tab.size();
    gives_a_width_and_height_for_150_percent(&person);
    tab.until_it_has_another_size_than(at_first);
    let at_100_percent = tab.size();

    until_the_window_is_at_150_percent(&person);
    person.types_the_line("echo typed-at-150-percent");
    tab.until_it_has_the_line("typed-at-150-percent");

    assert_eq!(tab.size().columns, at_100_percent.columns);
}
