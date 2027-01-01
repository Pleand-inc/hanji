use std::time::{Duration, Instant};

use hanji_app::app::App;
use hanji_app::drawing::address::PointedAddress;
use hanji_app::drawing::notice::{PlacedNotice, Side};
use hanji_app::drawing::screen::Cursor;
use hanji_app::notices::LastingState;
use hanji_app::own_look::Touch;
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Point};

use crate::app::{app_with_its_cells, next_picture};
use crate::world::{
    BACKGROUND, CELL, TEXT, colors, cursor_at, situation, terminal_with_the_cursor,
};

const NOT_COPIED: &str = "복사하지 못했어요";
const NOT_SAVED: &str = "탭을 저장하지 못했어요";
const CLAUDE_IS_MISSING: &str =
    "명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요";
const FOLDER_IS_GONE: &str =
    "폴더를 열 수 없어요: ~/work/gone. 설정에서 새 탭의 폴더를 바꿔 주세요";
const NOT_KEPT: &str = "적용했지만 저장하지 못했어요. 저장하기 전에 컴퓨터나 hanji가 다시 시작하면 적용이 풀려요. 디스크 공간을 확인해 주세요";
const HEIGHT_OF_A_LINE_OF_ONE_POINT: f32 = 1.25;
const HEIGHT_OF_ONE_LINE: f32 = 32.25;
const BESIDE_THE_LIST: Area = Area {
    x: 240.0,
    y: 0.0,
    width: 960.0,
    height: 800.0,
};
const LOWER_EDGE: f32 = 600.0 - 8.0;

fn end_beside(outer: Area, inner: Area) -> f32 {
    (outer.x + outer.width) - (inner.x + inner.width)
}

fn words_of(notice: &PlacedNotice) -> Vec<(Area, String)> {
    let shapes = notice.shapes(&colors(), Touch::AtRest).into_iter();
    let texts = shapes.filter_map(|shape| {
        if let Shape::Text { area, text, .. } = shape {
            Some((area, text))
        } else {
            None
        }
    });
    texts.collect()
}

fn in_a_place(text: &str, place: Area) -> PlacedNotice {
    PlacedNotice::of(text, (place, HEIGHT_OF_A_LINE_OF_ONE_POINT), Side::Top)
}

fn end_of(area: Area) -> f32 {
    area.y + area.height
}

fn in_the_row(row: u16) -> Cursor {
    Cursor {
        place: CellPlace { row, column: 0 },
        ..cursor_at(0)
    }
}

fn put_the_cursor(app: &mut App, cursor: Cursor) {
    app.scene.terminals = vec![terminal_with_the_cursor("a", cursor)];
}

fn app_with(cursor: Cursor, now: Instant) -> App {
    let mut app = app_with_its_cells(now);
    put_the_cursor(&mut app, cursor);
    next_picture(&mut app, now);
    app
}

fn place_after(app: &mut App, now: Instant) -> Area {
    next_picture(app, now);
    app.area_of_the_notice(now).unwrap()
}

#[test]
fn a_short_sentence_stands_in_the_middle_of_its_box_in_the_colors_of_the_terminals() {
    let notice = in_a_place(NOT_COPIED, BESIDE_THE_LIST);
    let (x, width) = if cfg!(windows) {
        (652.0, 137.0)
    } else {
        (657.0, 126.0)
    };
    let area = Area {
        x,
        y: 8.0,
        width,
        height: HEIGHT_OF_ONE_LINE,
    };
    let shapes = [
        Shape::Fill {
            area,
            radius: 10.0,
            color: TEXT.opaque(),
        },
        Shape::Text {
            area: Area {
                x: x + 8.0,
                y: 16.0,
                width: width - 16.0,
                height: 16.25,
            },
            look: TextLook {
                is_in_the_font_of_the_terminal: false,
                is_bold: false,
                size: 13.0,
            },
            align: TextAlign::Center,
            color: BACKGROUND.opaque(),
            text: NOT_COPIED.to_owned(),
        },
    ];
    assert_eq!(notice.area, area);
    assert_eq!(notice.shapes(&colors(), Touch::AtRest), shapes);
}

#[test]
fn the_box_leaves_between_8_and_30_points_beside_its_widest_line_as_it_is_drawn() {
    let measured = [
        (NOT_COPIED, 93.5, 107.6),
        (FOLDER_IS_GONE, 377.4, 416.7),
        (NOT_KEPT, 435.5, 448.9),
    ];
    for (text, on_macos, on_windows) in measured {
        let drawn: f32 = if cfg!(windows) { on_windows } else { on_macos };
        let beside_the_words = (in_a_place(text, BESIDE_THE_LIST).area.width - drawn) / 2.0;
        assert!(
            (8.0..=30.0).contains(&beside_the_words),
            "{text}: {beside_the_words}"
        );
    }
}

#[test]
fn a_word_of_the_widest_letters_gets_the_width_that_it_is_drawn_with() {
    let word = "W".repeat(20);
    let notice = in_a_place(&word, BESIDE_THE_LIST);
    let drawn = 20.0 * 0.962 * 13.0;
    assert!(
        words_of(&notice)
            .iter()
            .all(|(area, _)| area.width >= drawn),
        "{notice:?}"
    );
}

#[test]
fn a_long_sentence_goes_on_in_a_further_line_in_the_middle_of_a_box_for_480_points() {
    let narrow = Area {
        width: 480.0,
        ..BESIDE_THE_LIST
    };
    for (text, place, widest) in [
        (NOT_KEPT, BESIDE_THE_LIST, 480.0),
        (CLAUDE_IS_MISSING, narrow, 436.0),
    ] {
        let notice = in_a_place(text, place);
        let lines = words_of(&notice);
        let words: Vec<&str> = lines.iter().map(|(_, line)| line.as_str()).collect();
        assert_eq!(words.join(" "), text);
        assert_eq!(lines.len(), 2);
        assert!(notice.area.width <= widest + 2.0 * 14.0, "{notice:?}");
        assert!(
            lines.iter().all(|(area, _)| ((area.x - notice.area.x)
                - end_beside(notice.area, *area))
            .abs()
                < 0.01),
            "{notice:?}"
        );
        assert!(place.x + 8.0 <= notice.area.x);
    }
}

#[test]
fn a_word_that_is_wider_than_the_box_stands_alone_in_a_line_that_cuts_it() {
    let path = format!("~/{}", "a".repeat(100));
    let notice = in_a_place(&format!("없어요: {path} 폴더"), BESIDE_THE_LIST);
    let lines: Vec<String> = words_of(&notice)
        .into_iter()
        .map(|(_, line)| line)
        .collect();
    assert_eq!(lines, ["없어요:", &path, "폴더"]);
    assert_eq!(notice.area.width, 480.0 + 2.0 * 14.0);
}

#[test]
fn a_notice_stands_at_the_top_when_the_cursor_is_elsewhere_or_hidden() {
    let hidden = Cursor {
        is_hidden: true,
        ..in_the_row(0)
    };
    let now = Instant::now();
    for cursor in [in_the_row(20), hidden] {
        let mut app = app_with(cursor, now);
        app.notices.tell_what_happened(NOT_COPIED.to_owned(), now);
        assert_eq!(place_after(&mut app, now).y, 8.0);
    }
}

#[test]
fn a_notice_that_would_cover_the_row_of_the_cursor_stands_at_the_lower_edge() {
    let now = Instant::now();
    for row in [0, 1] {
        let mut app = app_with(in_the_row(row), now);
        app.notices.tell_what_happened(NOT_COPIED.to_owned(), now);
        assert_eq!(end_of(place_after(&mut app, now)), LOWER_EDGE);
    }
}

#[test]
fn a_notice_stays_on_its_side_until_it_leaves() {
    let now = Instant::now();
    let later = now + Duration::from_secs(3);
    let after_it = now + Duration::from_secs(7);
    let mut app = app_with(in_the_row(0), now);
    app.notices.tell_what_happened(NOT_COPIED.to_owned(), now);
    assert_eq!(end_of(place_after(&mut app, now)), LOWER_EDGE);

    put_the_cursor(&mut app, in_the_row(20));
    assert_eq!(end_of(place_after(&mut app, later)), LOWER_EDGE);

    app.orders_due(after_it);
    app.notices
        .tell_what_happened(NOT_COPIED.to_owned(), after_it);
    assert_eq!(place_after(&mut app, after_it).y, 8.0);
    put_the_cursor(&mut app, in_the_row(0));
    assert_eq!(place_after(&mut app, after_it).y, 8.0);
}

#[test]
fn a_notice_that_is_shown_again_looks_for_the_cursor_again() {
    let now = Instant::now();
    let after_the_later_one = now + Duration::from_secs(6);
    let mut app = app_with(in_the_row(20), now);
    app.notices
        .tell_that_it_lasts(LastingState::TabsNotSaved, NOT_SAVED.to_owned());
    assert_eq!(place_after(&mut app, now).y, 8.0);
    app.notices.tell_what_happened(NOT_COPIED.to_owned(), now);
    assert_eq!(place_after(&mut app, now).y, 8.0);

    put_the_cursor(&mut app, in_the_row(0));

    let again = place_after(&mut app, after_the_later_one);
    assert_eq!(app.notices.shown(after_the_later_one), Some(NOT_SAVED));
    assert_eq!(end_of(again), LOWER_EDGE);
}

#[test]
fn the_label_of_an_address_is_as_long_as_the_address_and_leaves_the_row_of_the_pointer() {
    let address = "https://example.org/a";
    let place = Area {
        y: 40.0,
        height: 560.0,
        ..BESIDE_THE_LIST
    };
    for (row_of_the_pointer, row_of_the_label) in [(50.0, 580.0), (585.0, 40.0)] {
        let pointed = PointedAddress {
            address: address.to_owned(),
            pointer: Point {
                x: 300.0,
                y: row_of_the_pointer,
            },
        };
        let label = Area {
            x: 240.0,
            y: row_of_the_label,
            width: 21.0 * CELL.width + 16.0,
            height: CELL.height,
        };
        assert_eq!(pointed.area_in(place, &situation()), label);
    }
}
