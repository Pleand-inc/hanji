#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::{Point, Size};
use hanji_protocol::terminal::{Status, StatusRecord};

use crate::drawn::{PLAIN_WINDOW, cursors, described, labels, last_picture};
use crate::pressed_keys::command;
use crate::rooms::{new_rooms, rooms_of_the_shown};
use crate::world::{World, tabs};

const LARGER_CELL: Size = Size {
    width: 11.0,
    height: 22.0,
};
const ROOM_WITH_LARGER_CELLS: (u16, u16) = (54, 25);
const LIST_THAT_SHOWS_THE_STATUS: &str = r#"
(column
  (map (lambda (tab)
         (text :height 20 (if (eq? (get tab :status) :working) "working" "quiet")))
       (get view :tabs)))"#;
const HACK_IS_MISSING: &str = "Hack 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요";

fn sizes_told(world: &World) -> Vec<f32> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::UseFonts(fonts) = order {
                Some(fonts.size)
            } else {
                None
            }
        })
        .collect()
}

fn point_of_the_cursor(world: &World) -> Point {
    cursors(last_picture(world))[0].0
}

fn with_text_one_point_larger() -> World {
    let mut world = World::of(tabs(2));
    world.cursor = (1, 2);
    world.show(10, &["ab", "cd"]);
    world.forget();
    world.cell_of_the_font = LARGER_CELL;
    world.press_and_let_go(command("="));
    world
}

#[test]
fn a_larger_text_is_drawn_and_the_new_room_is_told() {
    let world = with_text_one_point_larger();
    let (columns, rows) = ROOM_WITH_LARGER_CELLS;
    assert_eq!(sizes_told(&world), [15.0]);
    assert_eq!(new_rooms(&world), [(10, columns, rows)]);
    assert_eq!(point_of_the_cursor(&world), Point { x: 222.0, y: 52.0 });
}

#[test]
fn a_terminal_that_is_shown_after_the_change_has_the_new_size() {
    let mut world = with_text_one_point_larger();
    world.forget();
    world.press_and_let_go(command("2"));
    world.cursor = (2, 1);
    world.show(20, &["ab", "cd"]);
    let (columns, rows) = ROOM_WITH_LARGER_CELLS;
    assert_eq!(world.shown_tab(), Some(2));
    assert_eq!(rooms_of_the_shown(&world), [(20, columns, rows)]);
    assert_eq!(sizes_told(&world), [0.0; 0]);
    assert!((world.session.app.fonts.size() - 15.0).abs() < f32::EPSILON);
    assert_eq!(point_of_the_cursor(&world), Point { x: 211.0, y: 74.0 });
}

#[test]
fn a_part_that_is_built_again_tells_nothing_of_the_missing_font() {
    let options = "(set-options! :font-families '(\"Hack\"))";
    let parts = [PLAIN_WINDOW, "(row)", LIST_THAT_SHOWS_THE_STATUS];
    let mut world = described((tabs(1), options), parts);
    let texts = |world: &World| -> Vec<String> {
        let labels = labels(last_picture(world)).into_iter();
        labels.map(|(_, text)| text.to_owned()).collect()
    };
    assert_eq!(world.notice(), Some(HACK_IS_MISSING));
    world.wait(6_000);
    assert_eq!(world.notice(), None);
    assert_eq!(texts(&world), ["quiet"]);
    let working = StatusRecord {
        status: Status::Working,
        ..World::record()
    };
    world.report(10, working);
    assert_eq!(texts(&world), ["working"]);
    assert_eq!(world.notice(), None);
}
