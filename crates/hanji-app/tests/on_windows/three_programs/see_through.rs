#![cfg(test)]

use super::colors::ColorsOfTheWindow;
use super::drawing::types_out_the_words;
use super::other_window::OtherWindow;
use super::person::Person;
use super::picture::{Picture, Rgb};

const RED: Rgb = Rgb(255, 0, 0);
const BLUE: Rgb = Rgb(0, 0, 255);
const OVER_THE_OTHER_WINDOW: (usize, usize) = (640, 400);
const ON_THE_CELLS_OF_THE_PROGRAM: (usize, usize) = (672, 331);
const BLUE_CELLS_OVER_THE_OTHER_WINDOW: &str = "\x1b[20;50H\x1b[48;2;0;0;255m          \x1b[0m\r\n";
const LARGEST_DIFFERENCE: u8 = 3;
const SMALL: (i32, i32) = (700, 400);
const LARGE: (i32, i32) = (1_000, 680);
const OUTSIDE_THE_SMALL_WINDOW: (usize, usize) = (900, 600);

fn color_over(picture: &Picture, (x, y): (usize, usize)) -> Rgb {
    picture.at(x, y)
}

fn is_halfway(color: Rgb, one: Rgb, other: Rgb) -> bool {
    [
        (color.0, one.0, other.0),
        (color.1, one.1, other.1),
        (color.2, one.2, other.2),
    ]
    .into_iter()
    .all(|(color, one, other)| color.abs_diff(one.midpoint(other)) <= LARGEST_DIFFERENCE)
}

#[test]
fn the_ground_of_the_terminal_alone_lets_another_window_through_as_far_as_its_opacity() {
    let mut person = Person::at_the_keyboard("see-through");
    person.stage.runs_cmd_with_the_lines("set opacity 0.5");
    let behind = OtherWindow::in_front();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();

    person.until_the_window_shows("half of the other window", |picture| {
        let color = color_over(picture, OVER_THE_OTHER_WINDOW);
        ColorsOfTheWindow::of(picture).is_some_and(|colors| is_halfway(color, colors.terminal, RED))
    });

    types_out_the_words(&person, BLUE_CELLS_OVER_THE_OTHER_WINDOW);
    person.until_the_window_shows("opaque cells over the other window", |picture| {
        color_over(picture, ON_THE_CELLS_OF_THE_PROGRAM) == BLUE
    });

    person.stage.runs_cmd_with_the_lines("set opacity 1");
    person.until_the_window_shows("nothing of the other window", |picture| {
        let color = color_over(picture, OVER_THE_OTHER_WINDOW);
        ColorsOfTheWindow::of(picture).is_some_and(|colors| color == colors.terminal)
    });
    drop(behind);
}

#[test]
fn a_window_that_became_larger_is_drawn_to_its_edges() {
    let mut person = Person::at_the_keyboard("larger-window");
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.gives_the_window(SMALL.0, SMALL.1);
    person.picture_at_rest();

    person.gives_the_window(LARGE.0, LARGE.1);

    person.until_the_window_shows("the ground of the terminal in the new part", |picture| {
        let color = color_over(picture, OUTSIDE_THE_SMALL_WINDOW);
        ColorsOfTheWindow::of(picture).is_some_and(|colors| color == colors.terminal)
    });
}
