use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{
    CursorForm, Field, Item, LineKind, Picture, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};

use crate::world::clusters;

const TWO: [u8; 4] = [0, 0, 0, 0x40];
const HALF: [u8; 4] = [0, 0, 0, 0x3F];
const HANGUL: [u8; 7] = [3, 0, 0, 0, 0xED, 0x95, 0x9C];
const RED: Color = Color {
    red: 9,
    green: 8,
    blue: 7,
    alpha: 6,
};
const BYTES_OF_RED: [u8; 4] = [9, 8, 7, 6];
const POINT: Point = Point { x: 2.0, y: 0.5 };
const AREA: Area = Area {
    x: 2.0,
    y: 0.5,
    width: 0.5,
    height: 2.0,
};
const LOOK: TextLook = TextLook {
    is_in_the_font_of_the_terminal: true,
    is_bold: false,
    size: 2.0,
};

fn bytes_of(items: Vec<Item>) -> Vec<u8> {
    let order = Order::Draw {
        number: 7,
        picture: Picture {
            size: Size {
                width: 2.0,
                height: 0.5,
            },
            base: RED,
            items,
        },
    };
    order.message().unwrap()
}

fn bytes_of_the_only(item: Item) -> Vec<u8> {
    let head = bytes_of(Vec::new()).len();
    bytes_of(vec![item])[head..].to_vec()
}

fn bytes_of_the_area() -> Vec<u8> {
    [TWO, HALF, HALF, TWO].concat()
}

#[test]
fn a_picture_begins_with_its_number_size_base_and_count() {
    let picture = bytes_of(vec![Item::EndOfTheClip, Item::EndOfTheClip]);
    let expected = [
        &[23, 0, 0, 0, 1, 7, 0, 0, 0],
        &TWO[..],
        &HALF,
        &BYTES_OF_RED,
        &[2, 0, 0, 0, 10, 10],
    ];
    assert_eq!(picture, expected.concat());
}

#[test]
fn fills_outlines_and_places_are_written() {
    let area = bytes_of_the_area();
    let items = [
        (
            Item::Fill {
                area: AREA,
                radius: 0.5,
                color: RED,
            },
            [&[1], &area[..], &HALF, &BYTES_OF_RED].concat(),
        ),
        (
            Item::Outline {
                area: AREA,
                radius: 0.5,
                color: RED,
                thickness: 2.0,
            },
            [&[2], &area[..], &HALF, &BYTES_OF_RED, &TWO].concat(),
        ),
        (
            Item::TurningSign {
                area: AREA,
                step: 5,
                color: RED,
            },
            [&[7], &area[..], &[5], &BYTES_OF_RED].concat(),
        ),
        (Item::Clip(AREA), [&[9], &area[..]].concat()),
        (Item::PlaceOfTheInput(AREA), [&[11], &area[..]].concat()),
    ];
    for (item, bytes) in items {
        assert_eq!(bytes_of_the_only(item), bytes);
    }
}

#[test]
fn cells_are_written_with_the_place_of_each_character() {
    let item = Item::Cells {
        point: POINT,
        is_bold: false,
        is_italic: true,
        color: RED,
        clusters: clusters(&[(0, 1, "a"), (258, 2, "한")]),
    };
    let expected = [
        &[3],
        &TWO[..],
        &HALF,
        &[0, 1],
        &BYTES_OF_RED,
        &[2, 0],
        &[0, 0, 1, 1, 0, 0x61],
        &[2, 1, 2, 3, 0, 0xED, 0x95, 0x9C],
    ];
    assert_eq!(bytes_of_the_only(item), expected.concat());
}

#[test]
fn each_kind_of_line_has_its_number() {
    let kinds = [
        (LineKind::Straight, 1),
        (LineKind::Double, 2),
        (LineKind::Curly, 3),
        (LineKind::Dotted, 4),
        (LineKind::Dashed, 5),
        (LineKind::ThroughTheLetters, 6),
        (LineKind::AboveTheLetters, 7),
    ];
    for (kind, number) in kinds {
        let item = Item::Line {
            point: POINT,
            cells: 258,
            kind,
            color: RED,
        };
        let expected = [&[4], &TWO[..], &HALF, &[2, 1, number], &BYTES_OF_RED];
        assert_eq!(bytes_of_the_only(item), expected.concat());
    }
}

#[test]
fn each_form_of_the_cursor_has_its_number() {
    let forms = [
        (CursorForm::Block, 1),
        (CursorForm::Bar, 2),
        (CursorForm::Underline, 3),
        (CursorForm::Outline, 4),
    ];
    for (form, number) in forms {
        let item = Item::Cursor {
            point: POINT,
            cells: 2,
            form,
            color: RED,
        };
        let expected = [&[8], &TWO[..], &HALF, &[2, number], &BYTES_OF_RED];
        assert_eq!(bytes_of_the_only(item), expected.concat());
    }
}

#[test]
fn a_label_is_written_with_its_look_and_the_place_of_its_words() {
    for (align, number) in [
        (TextAlign::Start, 1),
        (TextAlign::Center, 2),
        (TextAlign::End, 3),
    ] {
        let label = Item::Label {
            area: AREA,
            look: LOOK,
            align,
            color: RED,
            text: "한".to_owned(),
        };
        let expected = [
            &[5],
            &bytes_of_the_area()[..],
            &[1, 0],
            &TWO,
            &[number],
            &BYTES_OF_RED,
            &HANGUL,
        ];
        assert_eq!(bytes_of_the_only(label), expected.concat());
    }
}

#[test]
fn a_field_is_written_with_its_look() {
    let area = bytes_of_the_area();
    let head = [&area[..], &[1, 0], &TWO, &BYTES_OF_RED].concat();
    let field = Item::Field(Field {
        area: AREA,
        look: LOOK,
        color: RED,
        color_of_the_cursor: Color { red: 1, ..RED },
        color_of_the_selection: Color { red: 2, ..RED },
        has_the_cursor_before_the_selection: true,
        before: "a".to_owned(),
        selected: "b".to_owned(),
        composition: "한".to_owned(),
        after: "c".to_owned(),
    });
    let rest = [
        &[1, 8, 7, 6, 2, 8, 7, 6][..],
        &[1, 1, 0, 0, 0, 0x61, 1, 0, 0, 0, 0x62],
        &HANGUL,
        &[1, 0, 0, 0, 0x63],
    ]
    .concat();
    assert_eq!(bytes_of_the_only(field), [&[6], &head[..], &rest].concat());
}
