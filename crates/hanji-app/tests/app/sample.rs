#![cfg(test)]

use hanji_app::drawing::grid::Grid;
use hanji_app::drawing::sample::{blinks_in_the_sample, items_of_the_sample};
use hanji_app::drawing::scene::Situation;
use hanji_app::motion::Step;
use hanji_configuration::description::{CursorOptions, CursorShape};
use hanji_configuration::drawn_shape::PlaceOfASample;
use hanji_configuration::pipe::picture::{CursorForm, Item};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::pipe::told::Metrics;

use crate::world::{BACKGROUND, colors, metrics, situation};

const COMMAND: &str = "$ pnpm run test";
const RESULT: &str = "통과 84개, 한글과 English 123";
const PLACE: PlaceOfASample = PlaceOfASample {
    area: Area {
        x: 100.0,
        y: 50.0,
        width: 560.0,
        height: 104.0,
    },
    radius: 10.0,
    padding: 16.0,
};
const GREEN: usize = 2;
const BRIGHT_GREEN: usize = 10;

type Letter = (f32, u16, u8, String);

fn drawn(situation: &Situation) -> Vec<Item> {
    items_of_the_sample(PLACE, situation)
}

fn drawn_in_cells_of(width: u16, height: u16) -> Vec<Item> {
    let metrics = Metrics {
        cell: Size {
            width: f32::from(width),
            height: f32::from(height),
        },
        width_in_pixels: 2 * width,
        height_in_pixels: 2 * height,
        ..metrics(1)
    };
    drawn(&Situation {
        grid: Grid::at_the_scale(2.0, &metrics).unwrap(),
        ..situation()
    })
}

fn letters_in(item: &Item) -> Vec<Letter> {
    if let Item::Cells {
        point, clusters, ..
    } = item
    {
        let letters = clusters.each();
        letters
            .map(|((column, cells), text)| (point.y, column, cells, text.to_owned()))
            .collect()
    } else {
        Vec::new()
    }
}

fn text_of(letters: &[Letter]) -> String {
    let mut text = String::new();
    let mut end = 0;
    for (_, column, cells, letter) in letters {
        text.push_str(&" ".repeat(usize::from(column - end)));
        text.push_str(letter);
        end = column + u16::from(*cells);
    }
    text
}

fn rows_of_text(items: &[Item]) -> Vec<(f32, String)> {
    let mut letters: Vec<Letter> = items.iter().flat_map(letters_in).collect();
    letters.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.1.cmp(&other.1)));
    let rows = letters.chunk_by(|one, next| one.0.total_cmp(&next.0).is_eq());
    rows.map(|row| (row[0].0, text_of(row))).collect()
}

fn verdict_in(items: &[Item]) -> (bool, Color) {
    let verdict = items.iter().find_map(|item| {
        if let Item::Cells {
            clusters,
            is_bold,
            color,
            ..
        } = item
            && clusters.each().any(|(_, text)| text == "통")
        {
            Some((*is_bold, *color))
        } else {
            None
        }
    });
    verdict.unwrap()
}

fn cursor_in(items: &[Item]) -> Option<(Point, CursorForm)> {
    items.iter().find_map(|item| {
        if let Item::Cursor { point, form, .. } = item {
            Some((*point, *form))
        } else {
            None
        }
    })
}

fn with_the_cursor(shape: CursorShape, blinks: bool) -> Situation {
    Situation {
        cursor: CursorOptions { shape, blinks },
        ..situation()
    }
}

#[test]
fn three_rows_stand_at_the_padding_with_a_block_after_the_prompt() {
    let items = drawn(&situation());
    assert_eq!(
        rows_of_text(&items),
        [
            (66.0, COMMAND.to_owned()),
            (86.0, RESULT.to_owned()),
            (106.0, "$".to_owned()),
        ]
    );
    let after_the_prompt = Point { x: 136.0, y: 106.0 };
    assert_eq!(
        cursor_in(&items),
        Some((after_the_prompt, CursorForm::Block))
    );
}

#[test]
fn the_verdict_is_bold_and_green_and_bright_when_bold_letters_are() {
    for (bold_is_bright, green) in [(false, GREEN), (true, BRIGHT_GREEN)] {
        let items = drawn(&Situation {
            bold_is_bright,
            ..situation()
        });
        assert_eq!(verdict_in(&items), (true, colors().named[green].opaque()));
    }
}

#[test]
fn the_ground_of_the_sample_lets_through_what_the_opacity_says() {
    for (opacity, alpha) in [(1.0, 255), (0.8, 204)] {
        let items = drawn(&Situation {
            opacity,
            ..situation()
        });
        let ground = Item::Fill {
            area: PLACE.area,
            radius: PLACE.radius,
            color: Color {
                alpha,
                ..BACKGROUND.opaque()
            },
        };
        assert_eq!(items.first(), Some(&ground));
        assert_eq!(items.get(1), Some(&Item::Clip(PLACE.area)));
        assert_eq!(items.last(), Some(&Item::EndOfTheClip));
    }
}

#[test]
fn the_cursor_has_the_shape_of_the_option_while_the_settings_take_the_keys() {
    for (shape, form) in [
        (CursorShape::Block, CursorForm::Block),
        (CursorShape::Bar, CursorForm::Bar),
        (CursorShape::Underline, CursorForm::Underline),
    ] {
        let with_the_settings = Situation {
            a_question_or_field_takes_the_keys: true,
            ..with_the_cursor(shape, false)
        };
        let (_, drawn) = cursor_in(&drawn(&with_the_settings)).unwrap();
        assert_eq!(drawn, form);
    }
}

#[test]
fn the_cursor_of_a_window_that_is_not_active_is_an_outline_that_stands_still() {
    let inactive = Situation {
        is_active: false,
        ..with_the_cursor(CursorShape::Block, true)
    };
    let (_, form) = cursor_in(&drawn(&inactive)).unwrap();
    assert_eq!(form, CursorForm::Outline);
    assert!(!blinks_in_the_sample(&inactive));
}

#[test]
fn the_cursor_comes_and_goes_when_the_option_says_so() {
    for (blinks, is_drawn) in [(true, false), (false, true)] {
        let between_two_blinks = Situation {
            step: Step {
                of_the_signs: 0,
                is_the_cursor_drawn: false,
            },
            ..with_the_cursor(CursorShape::Bar, blinks)
        };
        assert_eq!(blinks_in_the_sample(&between_two_blinks), blinks);
        assert_eq!(cursor_in(&drawn(&between_two_blinks)).is_some(), is_drawn);
    }
}

#[test]
fn a_larger_size_cuts_the_rows_over_the_one_with_the_cursor() {
    for (height, rows) in [
        (24, vec![COMMAND, RESULT, "$"]),
        (25, vec![RESULT, "$"]),
        (37, vec!["$"]),
        (72, vec!["$"]),
        (84, vec!["$"]),
    ] {
        let items = drawn_in_cells_of(10, height);
        let shown = rows_of_text(&items);
        let texts: Vec<&str> = shown.iter().map(|(_, text)| text.as_str()).collect();
        assert_eq!(texts, rows, "{height}");
        assert_eq!(shown[0].0, 66.0, "{height}");
        assert!(cursor_in(&items).is_some(), "{height}");
    }
}

#[test]
fn a_narrow_sample_shows_the_beginning_of_its_rows() {
    let narrow = PlaceOfASample {
        area: Area {
            width: 192.0,
            ..PLACE.area
        },
        ..PLACE
    };
    let items = items_of_the_sample(narrow, &situation());
    let shown = rows_of_text(&items);
    let texts: Vec<&str> = shown.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts, ["$ pnpm run test", "통과 84개, 한글과", "$"]);
    assert!(items.contains(&Item::Clip(Area {
        x: 116.0,
        y: 66.0,
        width: 160.0,
        height: 72.0,
    })));
}

#[test]
fn the_margin_of_the_terminals_moves_nothing_in_the_sample() {
    let with_a_margin = Situation {
        grid: situation().grid.with_a_margin_of(40.0),
        ..situation()
    };
    assert_eq!(drawn(&with_a_margin), drawn(&situation()));
}

#[test]
fn no_letter_that_is_typed_goes_to_the_sample() {
    let takes_letters = |item: &Item| matches!(item, Item::PlaceOfTheInput(_));
    assert!(!drawn(&situation()).iter().any(takes_letters));
}
