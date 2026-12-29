#![cfg(test)]

use super::colors::ColorsOfTheWindow;
use super::dragged_windows::ContentOfDraggedWindows;
use super::drawing::types_out_the_words;
use super::other_window::OtherWindow;
use super::person::Person;
use super::picture::{Picture, Rgb};
use super::places::rows_of_text;
use super::tab::Tab;
use crate::stage::wait_until;

const RED: Rgb = Rgb(255, 0, 0);
const BLUE: Rgb = Rgb(0, 0, 255);
const OVER_THE_OTHER_WINDOW: (usize, usize) = (640, 400);
const ON_THE_CELLS_OF_THE_PROGRAM: (usize, usize) = (672, 331);
const BLUE_CELLS_OVER_THE_OTHER_WINDOW: &str = "\x1b[20;50H\x1b[48;2;0;0;255m          \x1b[0m\r\n";
const LARGEST_DIFFERENCE: u8 = 3;
const SMALL: (i32, i32) = (700, 400);
const LARGE: (i32, i32) = (1_000, 680);
const OUTSIDE_THE_SMALL_WINDOW: (usize, usize) = (900, 600);
const WIDTH_OF_THE_LIST_AND_ITS_LINE: usize = 240;
const HEIGHT_IN_BOTH_WINDOWS: usize = 300;
const FROM_THE_PICTURE_TO_THE_EDGE: i32 = 3;
const LENGTH_OF_THE_DRAG: i32 = 200;
const BESIDE_THE_SMALL_WINDOW: (usize, usize) = (750, 200);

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

fn shows_half_of_the_other_window(picture: &Picture) -> bool {
    let color = color_over(picture, OVER_THE_OTHER_WINDOW);
    ColorsOfTheWindow::of(picture).is_some_and(|colors| is_halfway(color, colors.terminal, RED))
}

fn is_the_ground_of_the_terminal(picture: &Picture, place: (usize, usize)) -> bool {
    let color = color_over(picture, place);
    ColorsOfTheWindow::of(picture).is_some_and(|colors| color == colors.terminal)
}

fn parts_in_every_size(picture: &Picture) -> [Vec<Vec<Rgb>>; 2] {
    let list_and_its_line =
        picture.part(0..WIDTH_OF_THE_LIST_AND_ITS_LINE, 0..HEIGHT_IN_BOTH_WINDOWS);
    [list_and_its_line, rows_of_text(picture, 0..1)]
}

fn parts_of_a_small_window(person: &Person, tab: &mut Tab) -> [Vec<Vec<Rgb>>; 2] {
    tab.until_it_shows_a_prompt();
    assert_ne!(tab.lines()[0], "");
    person.gives_the_window(SMALL.0, SMALL.1);
    parts_in_every_size(&person.picture_at_rest())
}

#[test]
fn the_ground_of_the_terminal_alone_lets_another_window_through_as_far_as_its_opacity() {
    let mut person = Person::at_the_keyboard("see-through");
    person.stage.runs_cmd_with_the_lines("set opacity 0.5");
    let behind = OtherWindow::in_front();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    person.until_the_window_shows("half of the other window", shows_half_of_the_other_window);

    types_out_the_words(&person, BLUE_CELLS_OVER_THE_OTHER_WINDOW);
    person.until_the_window_shows("opaque cells over the other window", |picture| {
        color_over(picture, ON_THE_CELLS_OF_THE_PROGRAM) == BLUE
    });

    person.stage.runs_cmd_with_the_lines("set opacity 1");
    person.until_the_window_shows("nothing of the other window", |picture| {
        is_the_ground_of_the_terminal(picture, OVER_THE_OTHER_WINDOW)
    });

    person.stage.runs_cmd_with_the_lines("set opacity 0.5");
    person.until_the_window_shows("half of it again", shows_half_of_the_other_window);
    drop(behind);
}

#[test]
fn a_window_of_another_size_is_drawn_to_its_edges_with_each_part_at_its_place() {
    let mut person = Person::at_the_keyboard("another-size");
    let mut tab = person.opens_hanji();
    let of_the_small_window = parts_of_a_small_window(&person, &mut tab);

    person.gives_the_window(LARGE.0, LARGE.1);
    person.until_the_window_shows("the ground of the terminal in the new part", |picture| {
        is_the_ground_of_the_terminal(picture, OUTSIDE_THE_SMALL_WINDOW)
    });
    person.until_the_window_shows("the parts as they were in the small window", |picture| {
        parts_in_every_size(picture) == of_the_small_window
    });

    person.gives_the_window(SMALL.0, SMALL.1);
    person.until_the_window_shows("the parts as they were before", |picture| {
        parts_in_every_size(picture) == of_the_small_window
    });
}

#[test]
fn the_new_part_of_a_window_is_drawn_while_its_edge_is_still_dragged() {
    let content = ContentOfDraggedWindows::shown_for_now();
    let mut person = Person::at_the_keyboard("dragged-edge");
    let mut tab = person.opens_hanji();
    let before_the_drag = parts_of_a_small_window(&person, &mut tab);

    let (width, height) = person.width_and_height_of_the_picture();
    let on_the_edge = (width + FROM_THE_PICTURE_TO_THE_EDGE, height / 2);
    let held = person.drags_and_holds(on_the_edge, (width + LENGTH_OF_THE_DRAG, height / 2));

    wait_until("a wider window while the button is held", || {
        person.width_and_height_of_the_picture().0 > width + LENGTH_OF_THE_DRAG / 2
    });
    person.until_the_window_shows("the ground of the terminal beside the edge", |picture| {
        is_the_ground_of_the_terminal(picture, BESIDE_THE_SMALL_WINDOW)
            && parts_in_every_size(picture) == before_the_drag
    });
    drop(held);
    drop(content);
}
