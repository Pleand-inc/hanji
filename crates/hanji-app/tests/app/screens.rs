use hanji_app::drawing::screen::{Cursor, Dimensions, Screen, ScreenInUse, ScreenPart};
use hanji_configuration::pipe::elements::CellPlace;

use crate::world::{part_of, row_of};

fn text_of(screen: &Screen, row: u16) -> Option<String> {
    let row = screen.row(row)?;
    Some(
        (0..)
            .map_while(|column| row.cell(column))
            .map(|(_, text)| text)
            .collect(),
    )
}

fn screen_with(rows: &[&str]) -> Screen {
    let mut screen = Screen::default();
    screen.take(part_of(80, rows.iter().map(|text| row_of(text)).collect()));
    screen
}

fn change_of_the_row(place: u16, text: &str) -> ScreenPart {
    ScreenPart {
        dimensions: Dimensions {
            columns: 80,
            rows: 2,
        },
        changed_rows: vec![(place, row_of(text))],
        ..part_of(80, Vec::new())
    }
}

#[test]
fn a_changed_row_leaves_the_others_as_they_are() {
    let mut screen = screen_with(&["a", "b"]);
    screen.take(change_of_the_row(1, "c"));
    assert_eq!(text_of(&screen, 0), Some("a".to_owned()));
    assert_eq!(text_of(&screen, 1), Some("c".to_owned()));
}

#[test]
fn parts_of_one_change_appear_together_with_the_cursor() {
    let mut screen = screen_with(&["a", "b"]);
    let before = screen.cursor();
    let cursor = Cursor {
        place: CellPlace { row: 1, column: 1 },
        ..Cursor::default()
    };
    screen.take(ScreenPart {
        cursor,
        is_followed_by_more: true,
        ..change_of_the_row(0, "c")
    });
    assert_eq!(text_of(&screen, 0), Some("a".to_owned()));
    assert_eq!(screen.cursor(), before);
    screen.take(ScreenPart {
        cursor,
        ..change_of_the_row(1, "d")
    });
    assert_eq!(text_of(&screen, 0), Some("c".to_owned()));
    assert_eq!(text_of(&screen, 1), Some("d".to_owned()));
    assert_eq!(screen.cursor(), cursor);
}

#[test]
fn no_row_of_another_size_or_of_the_other_screen_is_kept() {
    let narrower = ScreenPart {
        dimensions: Dimensions {
            columns: 40,
            rows: 2,
        },
        ..change_of_the_row(1, "c")
    };
    let of_the_other_screen = ScreenPart {
        in_use: ScreenInUse::Alternate,
        ..change_of_the_row(1, "c")
    };
    for part in [narrower, of_the_other_screen] {
        let mut screen = screen_with(&["a", "b"]);
        screen.take(part);
        assert_eq!(text_of(&screen, 0), None);
        assert_eq!(text_of(&screen, 1), Some("c".to_owned()));
    }
}

#[test]
fn rows_stay_when_the_number_of_the_first_row_moves_on() {
    let mut screen = screen_with(&["a", "b"]);
    screen.take(ScreenPart {
        in_use: ScreenInUse::Main {
            number_of_the_first_row: 7,
        },
        ..change_of_the_row(1, "c")
    });
    assert_eq!(text_of(&screen, 0), Some("a".to_owned()));
}
