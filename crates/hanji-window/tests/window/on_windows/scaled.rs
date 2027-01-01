#![cfg(test)]

use hanji_configuration::pipe::picture::{
    Clusters, CursorForm, Field, Item, LineKind, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_window::both_windows::WindowOfHanji;
use hanji_window::missing_app::{MissingApp, PlacesOfTheReason};
use hanji_window::windows::reason::draw_the_reason_of;

use super::sheet::{BASE, RED, SIZE, Sheet, faces, faces_at};

const SIZE_OF_THE_FONT: f32 = 14.0;

fn area([x, y]: [f32; 2], scale: f32) -> Area {
    Area {
        x: x * scale,
        y: y * scale,
        width: 40.0 * scale,
        height: 20.0 * scale,
    }
}

fn point([x, y]: [f32; 2], scale: f32) -> Point {
    Point {
        x: x * scale,
        y: y * scale,
    }
}

fn look(is_in_the_font_of_the_terminal: bool, scale: f32) -> TextLook {
    TextLook {
        is_in_the_font_of_the_terminal,
        is_bold: false,
        size: 12.0 * scale,
    }
}

fn fill(area: Area, radius: f32) -> Item {
    Item::Fill {
        area,
        radius,
        color: RED,
    }
}

fn letters(point: Point) -> Item {
    let mut clusters = Clusters::default();
    clusters.push((1, 1), "a");
    clusters.push((2, 2), "한");
    Item::Cells {
        point,
        is_bold: false,
        is_italic: false,
        color: RED,
        clusters,
    }
}

fn label(area: Area, look: TextLook) -> Item {
    Item::Label {
        area,
        look,
        align: TextAlign::Start,
        color: RED,
        text: "a label".to_owned(),
    }
}

fn line(point: Point, kind: LineKind) -> Item {
    Item::Line {
        point,
        cells: 3,
        kind,
        color: RED,
    }
}

fn cursor(point: Point, form: CursorForm) -> Item {
    Item::Cursor {
        point,
        cells: 1,
        form,
        color: RED,
    }
}

fn field(area: Area, look: TextLook) -> Field {
    Field {
        area,
        look,
        color: RED,
        color_of_the_cursor: RED,
        color_of_the_selection: BASE,
        has_the_cursor_before_the_selection: false,
        before: "ab".to_owned(),
        selected: String::new(),
        composition: String::new(),
        after: String::new(),
    }
}

fn items_with_each_length_by(scale: f32) -> Vec<(&'static str, Vec<Item>)> {
    let place = [30.0, 40.0];
    let clipped = vec![
        Item::Clip(area(place, scale)),
        fill(Area::at_the_origin(SIZE), 0.0),
        Item::EndOfTheClip,
    ];
    vec![
        ("a fill", vec![fill(area(place, scale), 0.0)]),
        ("a round fill", vec![fill(area(place, scale), 8.0 * scale)]),
        ("a clip", clipped),
        (
            "an outline",
            vec![Item::Outline {
                area: area(place, scale),
                radius: 8.0 * scale,
                color: RED,
                thickness: 2.0 * scale,
            }],
        ),
        ("letters", vec![letters(point(place, scale))]),
        (
            "a label",
            vec![label(area(place, scale), look(false, scale))],
        ),
        (
            "a label of the terminal",
            vec![label(area(place, scale), look(true, scale))],
        ),
        (
            "a straight line",
            vec![line(point(place, scale), LineKind::Straight)],
        ),
        ("a wave", vec![line(point(place, scale), LineKind::Curly)]),
        (
            "a block",
            vec![cursor(point(place, scale), CursorForm::Block)],
        ),
        (
            "a sign",
            vec![Item::TurningSign {
                area: area(place, scale),
                step: 1,
                color: RED,
            }],
        ),
    ]
}

fn columns_of(sheet: &Sheet) -> Vec<u16> {
    let mut columns: Vec<u16> = sheet.ink().iter().map(|(column, _)| *column).collect();
    columns.sort_unstable();
    columns.dedup();
    columns
}

#[test]
fn each_item_at_150_percent_looks_as_one_with_each_length_one_and_a_half_times_at_100_percent() {
    let in_points = items_with_each_length_by(1.0);
    let in_pixels = items_with_each_length_by(1.5);
    for ((name, scaled), (_, larger)) in in_points.into_iter().zip(in_pixels) {
        let at_150_percent = Sheet::written_in(faces_at((&[], SIZE_OF_THE_FONT), 1.5), scaled);
        let at_100_percent = Sheet::written_in(faces(&[], SIZE_OF_THE_FONT * 1.5), larger);
        assert!(!at_150_percent.ink().is_empty(), "{name}");
        assert_eq!(at_150_percent.ink(), at_100_percent.ink(), "{name}");
    }
}

#[test]
fn a_fill_100_points_from_the_left_is_drawn_150_pixels_from_the_left_at_150_percent() {
    let item = fill(area([100.0, 40.0], 1.0), 0.0);
    let sheet = Sheet::written_in(faces_at((&[], SIZE_OF_THE_FONT), 1.5), vec![item]);
    let columns: Vec<u16> = (150..210).collect();
    assert_eq!(columns_of(&sheet), columns);
}

#[test]
fn a_thin_cursor_and_the_cursor_of_a_field_are_two_points_wide_at_150_percent() {
    let at_150_percent = || faces_at((&[], SIZE_OF_THE_FONT), 1.5);
    let bar = cursor(point([20.0, 40.0], 1.0), CursorForm::Bar);
    let bar = Sheet::written_in(at_150_percent(), vec![bar]);
    assert_eq!(columns_of(&bar), [30, 31, 32]);

    let without_a_text = Field {
        before: String::new(),
        ..field(area([20.0, 40.0], 1.0), look(true, 1.0))
    };
    let alone = Sheet::written_in(at_150_percent(), vec![Item::Field(without_a_text)]);
    assert_eq!(columns_of(&alone), [30, 31, 32]);
}

#[test]
fn the_text_of_a_field_is_measured_at_the_scale() {
    let drawn = |scale: f32, length: f32| {
        let field = field(area([20.0, 40.0], length), look(true, length));
        let faces = faces_at((&[], SIZE_OF_THE_FONT), scale);
        Sheet::written_in(faces, vec![Item::Field(field)])
    };
    let last_column = |sheet: &Sheet| columns_of(sheet).pop().unwrap();
    let start_of_the_cursor = last_column(&drawn(1.5, 1.0)) - 2;
    assert_eq!(start_of_the_cursor, last_column(&drawn(1.0, 1.5)) - 1);
}

#[test]
fn the_reason_of_a_missing_app_is_written_larger_at_150_percent() {
    let window = Size {
        width: SIZE.width / 1.5,
        height: SIZE.height / 1.5,
    };
    let written = |window: Size, scale: f32| {
        let places = PlacesOfTheReason::in_the_window(WindowOfHanji::Main, window);
        let sheet = Sheet::drawn_by(|session| {
            draw_the_reason_of(MissingApp::HasNoFile, session, (places, scale))
        });
        let rows = sheet.places_apart_from(sheet.color_at(0, 0));
        let first = rows.first().unwrap().1;
        let last = rows.last().unwrap().1;
        (first, last)
    };
    let (first, last) = written(SIZE, 1.0);
    let (first_at_the_scale, last_at_the_scale) = written(window, 1.5);
    assert!(last_at_the_scale - first_at_the_scale > last - first);
    let middle = 100;
    assert!(first_at_the_scale < middle && middle < last_at_the_scale);
}
