#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::order::ShapeOfTheMouse;
use hanji_configuration::pipe::picture::{CursorForm, Item};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::Told;
use hanji_protocol::answer::{Refusal, WouldStop};
use hanji_protocol::screen::CursorShape;

use super::shown::{
    are_open, choose_in, opened_with, press_in, press_the_key_of_the_settings, started_with,
};
use crate::drawn::{cursors, labels, last_picture};
use crate::pressed_keys::command;
use crate::shapes_of_the_mouse::{shape_at, tells_a_notice};
use crate::world::{World, row_of, tabs};

const HEIGHT: f32 = 104.0;
const WIDTH_WITH_ROOM_FOR_THE_COLUMN: f32 = 1_200.0;
const CANCEL: &str = "취소 esc";
const MILLISECONDS_OF_A_STEP: u64 = 250;
const STEPS_OF_A_BLINK: usize = 4;
const MILLISECONDS_UNTIL_THE_CURSOR_RESTS: u64 = 10_250;
const BLINKS: (&str, &str) = ("init.scm", "(set-options! :cursor-blink #t)");
const A_GROUND_OF_THE_PERSON: (&str, &str) = (
    "init.scm",
    "(set-options! :light-colors (table :background \"#123456\"))",
);
const HEIGHT_OF_A_LARGER_ROW: f32 = 24.0;
const SETTINGS_OF_THE_PERSON: &str = "
(define-part :settings
  (lambda (view options) (column (text \"설정 파일, init.scm\"))))";

fn sample_in(world: &World) -> Option<Area> {
    last_picture(world).items.iter().find_map(|item| {
        if let Item::Clip(area) = item
            && area.height.total_cmp(&HEIGHT).is_eq()
        {
            Some(*area)
        } else {
            None
        }
    })
}

fn covers_the_sample(world: &World, words: &str) -> bool {
    let items = &last_picture(world).items;
    let is_the_label = |item: &Item| matches!(item, Item::Label { text, .. } if text == words);
    let label = items.iter().rposition(is_the_label).unwrap();
    place_of_the_sample(world) < label
}

pub fn covers_the_sample_with_everything_in(world: &World, place: Area) -> bool {
    let items = &last_picture(world).items;
    let ground = |item: &Item| matches!(item, Item::Fill { area, .. } if *area == place);
    let covering = items.iter().rposition(ground).unwrap();
    place_of_the_sample(world) < covering
}

fn ground_of_the_sample(world: &World) -> Color {
    let sample = sample_in(world).unwrap();
    let mut items = last_picture(world).items.iter().rev();
    let ground = items.find_map(|item| {
        if let Item::Fill { area, color, .. } = item
            && *area == sample
        {
            Some(*color)
        } else {
            None
        }
    });
    ground.unwrap()
}

fn rows_in_the_sample(world: &World) -> Vec<f32> {
    let items = &last_picture(world).items;
    let inside = items[place_of_the_sample(world)..].iter();
    let mut rows: Vec<f32> = inside
        .filter_map(|item| {
            if let Item::Cells { point, .. } = item {
                Some(point.y)
            } else {
                None
            }
        })
        .collect();
    rows.sort_by(f32::total_cmp);
    rows.dedup_by(|one, other| one.total_cmp(other).is_eq());
    rows
}

fn place_that_cuts_the_sample(world: &World) -> Option<Area> {
    let before = &last_picture(world).items[..place_of_the_sample(world)];
    let mut open = Vec::new();
    for item in before {
        if let Item::Clip(area) = item {
            open.push(*area);
        } else if *item == Item::EndOfTheClip {
            open.pop();
        }
    }
    open.last().copied()
}

fn place_of_the_sample(world: &World) -> usize {
    let area = sample_in(world).unwrap();
    let items = &last_picture(world).items;
    items
        .iter()
        .position(|item| *item == Item::Clip(area))
        .unwrap()
}

fn cursors_in_a_blink(world: &mut World) -> Vec<Option<CursorForm>> {
    (0..STEPS_OF_A_BLINK)
        .map(|_| {
            world.wait(MILLISECONDS_OF_A_STEP);
            cursors(last_picture(world))
                .first()
                .map(|(_, form, _)| *form)
        })
        .collect()
}

fn middle_of(area: Area) -> Point {
    Point {
        x: area.x + area.width / 2.0,
        y: area.y + area.height / 2.0,
    }
}

#[test]
fn the_sample_stands_between_the_title_and_the_rows_as_wide_as_the_column() {
    let mut world = opened_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.width = WIDTH_WITH_ROOM_FOR_THE_COLUMN);
    let sample = sample_in(&world).unwrap();
    let drawn = labels(last_picture(&world));
    let top_of = |words: &str| {
        let (area, _) = drawn.iter().find(|(_, text)| *text == words).unwrap();
        area.y
    };
    assert_eq!(sample.width, 600.0);
    assert!(top_of("모양") < sample.y);
    assert!(sample.y + sample.height < top_of("글꼴"));
}

#[test]
fn each_choice_shows_in_the_sample() {
    let mut world = opened_with(tabs(1), &[]);
    let form = |world: &World| cursors(last_picture(world))[0].1;
    assert_eq!(form(&world), CursorForm::Block);

    choose_in(&mut world, "커서 모양", "막대");
    assert_eq!(form(&world), CursorForm::Bar);

    let sample = sample_in(&world);
    press_in(&mut world, "글자 크기", "크게");
    assert_eq!(sample_in(&world), sample);
}

#[test]
fn the_cursor_of_the_sample_blinks_from_the_moment_of_the_choice_and_rests_after_10_seconds() {
    let mut world = opened_with(tabs(1), &[]);
    world.wait(MILLISECONDS_UNTIL_THE_CURSOR_RESTS);
    assert_eq!(
        cursors_in_a_blink(&mut world),
        [Some(CursorForm::Block); STEPS_OF_A_BLINK]
    );

    choose_in(&mut world, "커서 깜빡임", "켬");
    let seen = cursors_in_a_blink(&mut world);
    assert!(seen.contains(&Some(CursorForm::Block)), "{seen:?}");
    assert!(seen.contains(&None), "{seen:?}");

    world.wait(MILLISECONDS_UNTIL_THE_CURSOR_RESTS);
    assert_eq!(
        cursors_in_a_blink(&mut world),
        [Some(CursorForm::Block); STEPS_OF_A_BLINK]
    );
}

#[test]
fn the_cursor_of_the_sample_blinks_when_the_menu_opens_the_settings_after_a_rest() {
    let mut world = started_with(tabs(1), &[BLINKS]);
    world.wait(MILLISECONDS_UNTIL_THE_CURSOR_RESTS);
    world.tell(Told::Chosen(MenuItem::OpenTheSettings.number()));
    assert!(are_open(&world));

    let seen = cursors_in_a_blink(&mut world);
    assert!(seen.contains(&Some(CursorForm::Block)), "{seen:?}");
    assert!(seen.contains(&None), "{seen:?}");
}

#[test]
fn a_program_that_asked_for_another_cursor_or_hid_it_changes_nothing_of_the_sample() {
    for is_shown in [true, false] {
        let mut world = started_with(tabs(1), &[]);
        let mut asking = world.screen_of(10, vec![row_of("text")]);
        asking.cursor.is_shown = is_shown;
        asking.cursor.shape = CursorShape::Bar;
        asking.cursor.blinks = Some(true);
        world.show_the_screen(asking);
        press_the_key_of_the_settings(&mut world);

        assert_eq!(
            cursors_in_a_blink(&mut world),
            [Some(CursorForm::Block); STEPS_OF_A_BLINK]
        );
    }
}

#[test]
fn the_cursor_of_the_sample_blinks_over_a_program_that_asked_for_a_steady_one() {
    let mut world = started_with(tabs(1), &[BLINKS]);
    let mut asking = world.screen_of(10, vec![row_of("text")]);
    asking.cursor.blinks = Some(false);
    world.show_the_screen(asking);
    press_the_key_of_the_settings(&mut world);

    assert!(cursors_in_a_blink(&mut world).contains(&None));
}

#[test]
fn a_size_by_a_key_and_the_colours_of_a_file_show_in_the_sample() {
    let mut world = started_with(tabs(1), &[A_GROUND_OF_THE_PERSON]);
    world.cell_of_the_font = Size {
        height: HEIGHT_OF_A_LARGER_ROW,
        ..world.cell_of_the_font
    };
    world.press_and_let_go(command("="));
    press_the_key_of_the_settings(&mut world);

    let ground = ground_of_the_sample(&world);
    assert_eq!((ground.red, ground.green, ground.blue), (0x12, 0x34, 0x56));
    let rows = rows_in_the_sample(&world);
    let [first, second, third] = rows.as_slice() else {
        panic!("{rows:?}");
    };
    assert_eq!(
        (second - first, third - second),
        (HEIGHT_OF_A_LARGER_ROW, HEIGHT_OF_A_LARGER_ROW)
    );
}

#[test]
fn a_press_and_a_drag_on_the_sample_do_nothing() {
    let mut world = opened_with(tabs(1), &[]);
    let before = last_picture(&world).clone();
    world.forget_the_messages();

    let middle = middle_of(sample_in(&world).unwrap());
    world.press_at(2, (middle, &[]));
    let end = Point {
        x: middle.x + 80.0,
        ..middle
    };
    world.drag_to((end, &[]));
    world.let_go_at(2, (end, &[]));
    assert_eq!(world.typed(10), "");
    assert_eq!(world.copied(), [""; 0]);
    assert_eq!(last_picture(&world).items, before.items);
}

#[test]
fn the_sample_scrolls_with_the_rows_and_is_cut_at_the_edge_of_their_place() {
    let mut world = started_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = 400.0);
    press_the_key_of_the_settings(&mut world);
    let before = sample_in(&world).unwrap();

    let middle = middle_of(before);
    let over_the_rows = Point { y: 200.0, ..middle };
    world.turn_the_wheel(-10.0, (over_the_rows, &[]));
    let after = sample_in(&world).unwrap();
    assert!(after.y < before.y, "{after:?}");
    assert_eq!(after.height, before.height);

    while sample_in(&world).is_some_and(|sample| sample.y + sample.height > 0.0) {
        let last = sample_in(&world);
        world.turn_the_wheel(-10.0, (over_the_rows, &[]));
        if sample_in(&world) == last {
            break;
        }
    }
    assert_eq!(cursors(last_picture(&world)), []);
}

#[test]
fn a_window_that_ends_in_the_sample_cuts_it_at_its_lower_edge() {
    let whole = opened_with(tabs(1), &[]);
    let sample = sample_in(&whole).unwrap();
    let mut world = started_with(tabs(1), &[]);
    world.change_the_window(|window| window.size.height = sample.y + HEIGHT / 2.0);
    press_the_key_of_the_settings(&mut world);

    assert_eq!(sample_in(&world), Some(sample));
    let cutting = place_that_cuts_the_sample(&world).unwrap();
    assert!(cutting.y <= sample.y, "{cutting:?}");
    assert!(
        cutting.y + cutting.height <= sample.y + HEIGHT / 2.0,
        "{cutting:?}"
    );
}

#[test]
fn nothing_is_read_aloud_between_the_title_and_the_first_row() {
    let world = opened_with(tabs(1), &[]);
    let sample = sample_in(&world).unwrap();
    let is_on_the_sample =
        |area: Area| area.y >= sample.y && area.y + area.height <= sample.y + sample.height;
    let told = world.told_elements().iter();
    let on_the_sample: Vec<&str> = told
        .filter(|element| element.area.x >= sample.x && is_on_the_sample(element.area))
        .map(|element| element.label.as_str())
        .collect();
    assert_eq!(on_the_sample, [""; 0]);
}

#[test]
fn a_question_stands_over_the_sample_and_leaves_its_cursor_a_block() {
    let mut world = started_with(tabs(1), &[]);
    world.press_and_let_go(command("w"));
    press_the_key_of_the_settings(&mut world);
    world
        .holder
        .refuse_the_last(Refusal::NeedsConfirmation(WouldStop::TheAgent));
    world.settle();
    assert!(covers_the_sample(&world, CANCEL));
    assert_eq!(cursors(last_picture(&world))[0].1, CursorForm::Block);
}

#[test]
fn a_notice_stands_over_the_sample() {
    let mut world = opened_with(tabs(1), &[]);
    tells_a_notice(&mut world);
    let notice = world.notice().unwrap().to_owned();
    assert!(covers_the_sample(&world, &notice));
}

#[test]
fn settings_of_the_person_without_a_sample_draw_none() {
    let world = opened_with(tabs(1), &[("init.scm", SETTINGS_OF_THE_PERSON)]);
    assert_eq!(sample_in(&world), None);
    assert_eq!(cursors(last_picture(&world)), []);
    assert_eq!(world.notice(), None);
}

#[test]
fn the_arrow_is_the_shape_of_the_mouse_over_the_sample() {
    let mut world = opened_with(tabs(1), &[]);
    let middle = middle_of(sample_in(&world).unwrap());
    assert_eq!(shape_at(&mut world, middle), ShapeOfTheMouse::Arrow);
}
