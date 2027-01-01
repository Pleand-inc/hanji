#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Point};
use hanji_window::lines::field::{EndsOfTheParts, PlacesInAField};
use hanji_window::lines::middle_of_the_edge;
use hanji_window::lines::turning::TurningArc;

const AREA: Area = Area {
    x: 100.0,
    y: 20.0,
    width: 60.0,
    height: 16.0,
};

fn places(before: f32, selected: f32, composition: f32) -> PlacesInAField {
    PlacesInAField::of(
        AREA,
        EndsOfTheParts {
            before,
            selected,
            composition,
            cursor: composition,
        },
        2.0,
    )
}

fn places_with_the_cursor_before(before: f32, selected: f32) -> PlacesInAField {
    PlacesInAField::of(
        AREA,
        EndsOfTheParts {
            before,
            selected,
            composition: selected,
            cursor: before,
        },
        2.0,
    )
}

fn part_of_the_area(x: f32, width: f32) -> Area {
    Area { x, width, ..AREA }
}

fn is_near(one: Point, x: f32, y: f32) -> bool {
    (one.x - x).abs() < 0.001 && (one.y - y).abs() < 0.001
}

#[test]
fn the_cursor_stands_behind_the_text_before_it() {
    let places = places(20.0, 20.0, 20.0);
    assert_eq!(places.start_of_the_text, 100.0);
    assert_eq!(places.cursor, part_of_the_area(120.0, 2.0));
    assert_eq!(places.selection.width, 0.0);
}

#[test]
fn the_selection_lies_between_the_text_before_it_and_the_cursor() {
    let places = places(20.0, 35.0, 35.0);
    assert_eq!(places.selection, part_of_the_area(120.0, 15.0));
    assert_eq!(places.cursor.x, 135.0);
}

#[test]
fn the_cursor_and_the_input_stand_before_a_selection_that_grew_to_the_left() {
    let places = places_with_the_cursor_before(20.0, 35.0);
    assert_eq!(places.selection, part_of_the_area(120.0, 15.0));
    assert_eq!(places.cursor, part_of_the_area(120.0, 2.0));
    assert_eq!(places.input, places.cursor);
    assert_eq!(places.line_under_the_composition(1.0).width, 0.0);
}

#[test]
fn a_long_text_shows_the_end_of_the_selection_at_which_the_cursor_stands() {
    let places = places_with_the_cursor_before(10.0, 200.0);
    assert_eq!(places.start_of_the_text, 100.0);
    assert_eq!(places.cursor.x, 110.0);
}

#[test]
fn a_composition_lies_between_the_place_of_the_input_and_the_cursor() {
    let places = places(20.0, 20.0, 30.0);
    assert_eq!(places.input, part_of_the_area(120.0, 2.0));
    assert_eq!(places.cursor.x, 130.0);
}

#[test]
fn the_line_under_a_composition_is_the_lowest_part_of_the_field_up_to_the_cursor() {
    let line = places(20.0, 20.0, 30.0).line_under_the_composition(1.0);
    let lowest = Area {
        x: 120.0,
        y: 35.0,
        width: 10.0,
        height: 1.0,
    };
    assert_eq!(line, lowest);
}

#[test]
fn a_text_moves_to_the_left_from_the_width_at_which_the_cursor_would_leave_the_field() {
    let starts = [58.0, 59.0, 200.0].map(|end| places(end, end, end).start_of_the_text);
    assert_eq!(starts, [100.0, 99.0, -42.0]);
    let cursor = places(200.0, 200.0, 200.0).cursor;
    assert_eq!(cursor, part_of_the_area(158.0, 2.0));
}

#[test]
fn each_part_of_a_field_begins_on_the_pixel_in_which_the_text_before_it_ends() {
    let short = places(20.7, 35.6, 40.5);
    assert_eq!(short.selection, part_of_the_area(120.0, 15.0));
    assert_eq!(short.composition, part_of_the_area(135.0, 5.0));
    assert_eq!(short.input, part_of_the_area(135.0, 2.0));
    assert_eq!(short.cursor, part_of_the_area(140.0, 2.0));
    let long = places(200.6, 200.6, 200.6);
    assert_eq!(long.start_of_the_text, -42.0);
    assert_eq!(long.cursor, part_of_the_area(158.0, 2.0));
}

#[test]
fn a_selection_moves_with_a_text_that_is_longer_than_its_field() {
    let places = places(180.0, 200.0, 200.0);
    assert_eq!(places.selection, part_of_the_area(138.0, 20.0));
}

#[test]
fn the_edge_of_an_area_lies_inside_it() {
    let middle = Area {
        x: 101.0,
        y: 21.0,
        width: 58.0,
        height: 14.0,
    };
    assert_eq!(middle_of_the_edge(AREA, 2.0), Some(middle));
}

#[test]
fn an_area_that_is_thinner_than_its_edge_has_none() {
    let low = Area {
        height: 1.0,
        ..AREA
    };
    assert_eq!(middle_of_the_edge(low, 2.0), None);
    let narrow = Area { width: 1.0, ..AREA };
    assert_eq!(middle_of_the_edge(narrow, 2.0), None);
}

#[test]
fn a_turning_sign_goes_three_quarters_around_the_middle_of_its_area() {
    let arc = TurningArc::of(AREA, 0);
    assert_eq!(arc.thickness, 2.0);
    let first = arc.overlapping_strokes.first().unwrap().0;
    let last = arc.overlapping_strokes.last().unwrap().1;
    assert!(is_near(first, 130.0, 21.0), "{first:?}");
    assert!(is_near(last, 123.0, 28.0), "{last:?}");
    for (start, _) in &arc.overlapping_strokes {
        assert!((start.x - 130.0).hypot(start.y - 28.0) < 7.001);
    }
}

#[test]
fn each_stroke_of_a_turning_sign_begins_before_the_one_before_it_ends() {
    let strokes = TurningArc::of(AREA, 0).overlapping_strokes;
    for (one, next_but_one) in strokes.iter().zip(strokes.iter().skip(2)) {
        assert_eq!(one.1, next_but_one.0);
    }
}

#[test]
fn a_turning_sign_is_back_at_its_first_form_after_eight_steps() {
    let forms: Vec<TurningArc> = (0..8).map(|step| TurningArc::of(AREA, step)).collect();
    for (step, form) in forms.iter().enumerate() {
        assert!(!forms[..step].contains(form), "{step}");
    }
    assert_eq!(TurningArc::of(AREA, 8), forms[0]);
    let quarter = forms[2].overlapping_strokes.first().unwrap().0;
    assert!(is_near(quarter, 137.0, 28.0), "{quarter:?}");
}

#[test]
fn a_turning_sign_without_room_has_the_thinnest_line_and_no_length() {
    let arc = TurningArc::of(Area::default(), 3);
    assert_eq!(arc.thickness, 1.0);
    let nowhere = Point::default();
    assert!(
        arc.overlapping_strokes
            .iter()
            .all(|stroke| *stroke == (nowhere, nowhere))
    );
}
