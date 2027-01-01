#![cfg(test)]

use std::ops::Range;

use hanji_configuration::pipe::picture::{Field, Item, TextLook};
use hanji_configuration::pipe::shape::{Area, Color};

use super::sheet::{BASE, RED, Sheet, are_in, faces};

const AREA: Area = Area {
    x: 40.0,
    y: 60.0,
    width: 200.0,
    height: 30.0,
};
const ROW_ABOVE_THE_LETTERS: u16 = 60;
const GREEN: Color = Color {
    red: 0,
    green: 255,
    blue: 0,
    alpha: 255,
};
const BLUE: Color = Color {
    red: 0,
    green: 0,
    blue: 255,
    alpha: 255,
};

fn field(before: &str) -> Field {
    Field {
        area: AREA,
        look: TextLook {
            is_in_the_font_of_the_terminal: true,
            is_bold: false,
            size: 14.0,
        },
        color: RED,
        color_of_the_cursor: GREEN,
        color_of_the_selection: BLUE,
        has_the_cursor_before_the_selection: false,
        before: before.to_owned(),
        selected: String::new(),
        composition: String::new(),
        after: String::new(),
    }
}

fn drawn(field: Field) -> Sheet {
    Sheet::with(vec![Item::Field(field)])
}

fn columns_above_the_letters(sheet: &Sheet, color: Color) -> Vec<u16> {
    (0..320)
        .filter(|column| sheet.color_at(*column, ROW_ABOVE_THE_LETTERS) == color)
        .collect()
}

fn cursor(sheet: &Sheet) -> u16 {
    let [column] = columns_above_the_letters(sheet, GREEN).try_into().unwrap();
    column
}

fn letters_in(sheet: &Sheet, columns: Range<u16>) -> Vec<(u16, u16, [u8; 3])> {
    sheet
        .ink()
        .into_iter()
        .filter(|(column, _)| columns.contains(column))
        .map(|(column, row)| (column, row, sheet.color_at(column, row)))
        .filter(|(_, _, color)| ![GREEN, BLUE].contains(color))
        .map(|(column, row, color)| (column, row, [color.red, color.green, color.blue]))
        .collect()
}

fn has_letters_in(sheet: &Sheet, columns: Range<u16>) -> bool {
    !letters_in(sheet, columns).is_empty()
}

fn sign(step: u8) -> Vec<(u16, u16)> {
    let area = Area {
        width: 16.0,
        height: 16.0,
        ..AREA
    };
    let sheet = Sheet::with(vec![Item::TurningSign {
        area,
        step,
        color: RED,
    }]);
    let ink = sheet.ink();
    assert!(are_in(&ink, area), "{step}");
    ink
}

fn outline(radius: f32, thickness: f32) -> Sheet {
    Sheet::with(vec![Item::Outline {
        area: AREA,
        radius,
        color: RED,
        thickness,
    }])
}

#[test]
fn an_outline_goes_around_its_area_and_leaves_the_middle_out() {
    let sheet = outline(0.0, 2.0);
    let ink = sheet.ink();
    assert!(are_in(&ink, AREA));
    assert_eq!(ink.len(), 200 * 30 - 196 * 26);
    assert_eq!(sheet.color_at(40, 60), RED);
    assert_eq!(sheet.color_at(239, 89), RED);
}

#[test]
fn an_outline_with_a_radius_leaves_its_corners_out() {
    let sheet = outline(10.0, 2.0);
    assert_eq!(sheet.color_at(40, 60), BASE);
    assert_eq!(sheet.color_at(140, 60), RED);
    assert_eq!(sheet.color_at(140, 75), BASE);
}

#[test]
fn an_outline_that_is_thinner_than_a_pixel_is_drawn_as_one() {
    let ink = outline(0.0, 0.4).ink();
    assert_eq!(ink.len(), 200 * 30 - 198 * 28);
}

#[test]
fn the_selected_part_of_a_field_is_drawn_on_its_color_right_of_the_text_before_it() {
    let sheet = drawn(Field {
        selected: "cd".to_owned(),
        ..field("ab")
    });
    let start = cursor(&drawn(field("ab")));
    let end = cursor(&drawn(field("abcd")));
    let selection: Vec<u16> = (start..end).collect();
    assert_eq!(columns_above_the_letters(&sheet, BLUE), selection);
    assert_eq!(cursor(&sheet), end);
    assert!(has_letters_in(&sheet, start..end));
}

#[test]
fn the_cursor_stands_before_a_selected_part_that_grew_to_the_left() {
    let with_the_cursor = |has_the_cursor_before_the_selection| {
        drawn(Field {
            selected: "cd".to_owned(),
            has_the_cursor_before_the_selection,
            ..field("ab")
        })
    };
    let start = cursor(&with_the_cursor(true));
    assert_eq!(start, cursor(&drawn(field("ab"))));
    let end = cursor(&with_the_cursor(false));
    let selection: Vec<u16> = (start + 1..end).collect();
    assert_eq!(
        columns_above_the_letters(&with_the_cursor(true), BLUE),
        selection
    );
}

#[test]
fn the_cursor_of_a_field_covers_no_stroke_of_the_thin_letter_behind_it() {
    for before in ["", "fix ", "fix the ", "ii ", "a"] {
        let with_the_cursor = |has_the_cursor_before_the_selection| {
            drawn(Field {
                look: TextLook {
                    is_in_the_font_of_the_terminal: false,
                    is_bold: false,
                    size: 13.0,
                },
                selected: "login".to_owned(),
                has_the_cursor_before_the_selection,
                ..field(before)
            })
        };
        let covered = cursor(&with_the_cursor(true));
        let without_it = with_the_cursor(false);
        let has_a_stroke = |column: u16| {
            (60..90).any(|row| {
                let color = without_it.color_at(column, row);
                color.red > color.blue
            })
        };
        assert!(!has_a_stroke(covered), "{before}");
        assert!((covered + 1..covered + 4).any(has_a_stroke), "{before}");
    }
}

#[test]
fn the_cursor_of_a_field_stands_between_the_text_before_it_and_the_text_after_it() {
    let alone = drawn(field("ab"));
    let with_a_text_after = drawn(Field {
        after: "cd".to_owned(),
        ..field("ab")
    });
    let column = cursor(&with_a_text_after);
    assert_eq!(column, cursor(&alone));
    assert!(has_letters_in(&with_a_text_after, 0..column));
    assert!(has_letters_in(&with_a_text_after, column + 4..320));
    assert!(!has_letters_in(&alone, column + 4..320));
}

#[test]
fn a_composition_is_underlined_before_the_cursor_of_its_field() {
    let composed = drawn(Field {
        composition: "한".to_owned(),
        ..field("a")
    });
    let typed = drawn(field("a한"));
    let start = cursor(&drawn(field("a")));
    let end = cursor(&typed);
    assert_eq!(cursor(&composed), end);
    assert_eq!(
        letters_in(&composed, 0..start - 1),
        letters_in(&typed, 0..start - 1)
    );
    assert_ne!(
        letters_in(&composed, start..end),
        letters_in(&typed, start..end)
    );
}

#[test]
fn a_text_that_is_longer_than_its_field_shows_its_last_letters_and_the_cursor_inside_it() {
    let cell = faces(&[], 14.0).cell.width;
    let area = Area {
        width: 10.0 * f32::from(cell),
        ..AREA
    };
    let end = 40 + 10 * cell;
    let ending_in = |letter: &str| {
        drawn(Field {
            area,
            ..field(&["m".repeat(29).as_str(), letter].concat())
        })
    };
    let (one, other) = (ending_in("m"), ending_in("i"));
    for sheet in [&one, &other] {
        assert!(are_in(&sheet.ink(), area));
        assert_eq!(cursor(sheet), end - 1);
    }
    let start_of_the_last_letter = end - 1 - cell;
    let before = 40..start_of_the_last_letter - 1;
    assert!(has_letters_in(&one, before.clone()));
    assert_eq!(letters_in(&one, before.clone()), letters_in(&other, before));
    let last = start_of_the_last_letter..end - 1;
    assert_ne!(letters_in(&one, last.clone()), letters_in(&other, last));
}

#[test]
fn a_turning_sign_is_drawn_in_its_area_in_another_form_at_each_step() {
    let forms = [0, 1, 2, 3, 4, 5, 6, 7].map(sign);
    for (step, form) in forms.iter().enumerate() {
        assert!(!forms[..step].contains(form), "{step}");
    }
}
