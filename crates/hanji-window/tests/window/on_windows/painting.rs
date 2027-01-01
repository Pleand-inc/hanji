#![cfg(test)]

use hanji_configuration::pipe::picture::{
    Clusters, CursorForm, Item, LineKind, TextAlign, TextLook,
};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_window::both_windows::WindowOfHanji;
use hanji_window::missing_app::{MissingApp, PlacesOfTheReason};
use hanji_window::windows::reason::draw_the_reason_of;

use super::sheet::{BASE, RED, SIZE, Sheet, are_in, faces, faces_at};

const PLACE: Point = Point { x: 40.0, y: 60.0 };
const AREA: Area = Area {
    x: 40.0,
    y: 60.0,
    width: 50.0,
    height: 30.0,
};
const LOOK: TextLook = TextLook {
    is_in_the_font_of_the_terminal: false,
    is_bold: false,
    size: 16.0,
};
const PLACE_OF_A_BUTTON: Area = Area {
    x: 40.0,
    y: 60.0,
    width: 48.0,
    height: 20.0,
};
const WORDS_THAT_FIT: &str = "닫기";
const WORDS_THAT_DO_NOT_FIT: &str = "다시 시작하기";
const KEY_THAT_FITS: &str = "Ctrl+T";
const KEY_THAT_DOES_NOT_FIT: &str = "Ctrl+Shift+T";

fn fill(area: Area) -> Item {
    Item::Fill {
        area,
        radius: 0.0,
        color: RED,
    }
}

fn room_of(cells: u8) -> Area {
    let cell = faces(&[], 20.0).cell;
    Area {
        x: PLACE.x,
        y: PLACE.y,
        width: f32::from(cells) * f32::from(cell.width),
        height: f32::from(cell.height),
    }
}

fn cells(text: &str, (is_bold, is_italic): (bool, bool)) -> Item {
    let mut clusters = Clusters::default();
    clusters.push((1, 2), text);
    Item::Cells {
        point: PLACE,
        is_bold,
        is_italic,
        color: RED,
        clusters,
    }
}

fn written(text: &str, look: (bool, bool)) -> Sheet {
    Sheet::with(vec![cells(text, look)])
}

fn cursor(form: CursorForm) -> Vec<(u16, u16)> {
    Sheet::with(vec![Item::Cursor {
        point: PLACE,
        cells: 1,
        form,
        color: RED,
    }])
    .ink()
}

fn line(kind: LineKind) -> Vec<(u16, u16)> {
    Sheet::with(vec![Item::Line {
        point: PLACE,
        cells: 2,
        kind,
        color: RED,
    }])
    .ink()
}

fn label(look: TextLook) -> Vec<(u16, u16)> {
    Sheet::with(vec![Item::Label {
        area: AREA,
        look,
        align: TextAlign::Start,
        color: RED,
        text: "a label that is longer than its room".to_owned(),
    }])
    .ink()
}

fn on_a_button((text, align): (&str, TextAlign), scale: f32) -> Vec<(u16, u16)> {
    let label = Item::Label {
        area: PLACE_OF_A_BUTTON,
        look: TextLook { size: 12.0, ..LOOK },
        align,
        color: RED,
        text: text.to_owned(),
    };
    Sheet::written_in(faces_at((&[], 20.0), scale), vec![label]).ink()
}

fn first_and_last_column(ink: &[(u16, u16)]) -> (f32, f32) {
    let columns = || ink.iter().map(|(column, _)| *column);
    let first = columns().min().unwrap();
    let last = columns().max().unwrap();
    (f32::from(first), f32::from(last) + 1.0)
}

#[test]
fn a_fill_has_its_color_in_its_area_and_the_base_around_it() {
    let sheet = Sheet::with(vec![fill(AREA)]);
    assert_eq!(sheet.color_at(40, 60), RED);
    assert_eq!(sheet.color_at(89, 89), RED);
    assert_eq!(sheet.ink().len(), 50 * 30);
}

#[test]
fn a_ground_that_is_not_opaque_keeps_its_opacity_under_an_opaque_fill_and_opaque_letters() {
    let ground = Color { alpha: 128, ..BASE };
    let drawn_on_it = |item| Sheet::on_the_ground(ground, (faces(&[], 40.0), vec![item]));

    let sheet = drawn_on_it(fill(AREA));
    assert_eq!(sheet.color_at(0, 0).alpha, 128);
    assert_eq!(sheet.color_at(40, 60), RED);

    let sheet = drawn_on_it(Item::Fill {
        area: AREA,
        radius: 0.0,
        color: Color { alpha: 128, ..RED },
    });
    assert!(sheet.color_at(40, 60).alpha.abs_diff(192) <= 1);

    let sheet = drawn_on_it(cells("한", (true, false)));
    let ink = sheet.places_apart_from(sheet.color_at(0, 0));
    assert!(ink.iter().any(|(x, y)| sheet.color_at(*x, *y) == RED));
}

#[test]
fn a_fill_with_a_radius_leaves_its_corners_out() {
    let sheet = Sheet::with(vec![Item::Fill {
        area: AREA,
        radius: 10.0,
        color: RED,
    }]);
    assert_eq!(sheet.color_at(40, 60), BASE);
    assert_eq!(sheet.color_at(65, 75), RED);
}

#[test]
fn a_clip_holds_what_is_drawn_until_it_ends() {
    let inner = Area {
        x: 50.0,
        width: 10.0,
        ..AREA
    };
    let after = Area { x: 200.0, ..AREA };
    let sheet = Sheet::with(vec![
        Item::Clip(AREA),
        Item::Clip(inner),
        fill(Area::at_the_origin(SIZE)),
        Item::EndOfTheClip,
        Item::EndOfTheClip,
        fill(after),
    ]);
    assert_eq!(sheet.color_at(49, 70), BASE);
    assert_eq!(sheet.color_at(50, 70), RED);
    assert_eq!(sheet.color_at(60, 70), BASE);
    assert_eq!(sheet.color_at(200, 70), RED);
}

#[test]
fn a_text_is_drawn_in_its_cells() {
    let cell = room_of(1);
    let room = Area {
        x: cell.x + cell.width,
        width: 2.0 * cell.width,
        ..cell
    };
    for text in ["ab", "한", "abcdef"] {
        assert!(are_in(&written(text, (false, false)).ink(), room), "{text}");
    }
}

#[test]
fn a_hangul_syllable_fills_most_of_its_cells_and_stays_in_its_row() {
    let row = room_of(1);
    for families in [&[][..], &["Consolas"], &["Consolas", "Malgun Gothic"]] {
        for scale in [1.0, 1.5] {
            let faces = faces_at((families, 20.0), scale);
            let cell = faces.cell;
            let ink = Sheet::written_in(faces, vec![cells("뷁", (false, false))]).ink();
            let (first, last) = first_and_last_column(&ink);
            let room = 2.0 * f32::from(cell.width);
            assert!(last - first > 0.7 * room, "{families:?} at {scale}");
            let place = Area {
                x: row.x * scale + f32::from(cell.width),
                y: row.y * scale,
                width: room,
                height: f32::from(cell.height),
            };
            assert!(are_in(&ink, place), "{families:?} at {scale}");
        }
    }
}

#[test]
fn bold_and_italic_letters_look_different() {
    let looks = [(false, false), (true, false), (false, true), (true, true)];
    let drawn = looks.map(|look| written("ab", look).ink());
    for (index, ink) in drawn.iter().enumerate() {
        assert!(!drawn[..index].contains(ink), "{:?}", looks[index]);
    }
}

#[test]
fn letters_that_the_font_lacks_come_from_another_font() {
    let without_a_family = written("\u{10FFFD}", (false, false)).ink();
    let first = written("한", (false, false)).ink();
    let second = written("글", (false, false)).ink();
    assert_ne!(first, second);
    assert_ne!(first, without_a_family);
}

#[test]
fn each_kind_of_line_is_drawn_apart_in_its_cells() {
    let kinds = [
        LineKind::Straight,
        LineKind::Double,
        LineKind::Curly,
        LineKind::Dotted,
        LineKind::Dashed,
        LineKind::ThroughTheLetters,
        LineKind::AboveTheLetters,
    ];
    let drawn = kinds.map(line);
    for (index, ink) in drawn.iter().enumerate() {
        assert!(are_in(ink, room_of(2)), "{:?}", kinds[index]);
        assert!(!drawn[..index].contains(ink), "{:?}", kinds[index]);
    }
}

#[test]
fn a_cursor_has_the_form_of_its_order() {
    let cell = room_of(1);
    let block = cursor(CursorForm::Block);
    assert!(are_in(&block, cell));
    assert_eq!(Sheet::with(vec![fill(cell)]).ink(), block);
    let bar = Area { width: 2.0, ..cell };
    assert!(are_in(&cursor(CursorForm::Bar), bar));
    let underline = Area {
        y: cell.y + cell.height - 2.0,
        height: 2.0,
        ..cell
    };
    assert!(are_in(&cursor(CursorForm::Underline), underline));
    let outline = cursor(CursorForm::Outline);
    assert!(are_in(&outline, cell));
    assert!(outline.contains(&(40, 60)));
    assert!(!outline.contains(&(42, 62)));
}

#[test]
fn a_label_is_cut_at_the_end_of_its_area() {
    let of_the_interface = label(LOOK);
    let of_the_terminal = label(TextLook {
        is_in_the_font_of_the_terminal: true,
        ..LOOK
    });
    let bold = label(TextLook {
        is_bold: true,
        ..LOOK
    });
    for ink in [&of_the_interface, &of_the_terminal, &bold] {
        assert!(are_in(ink, AREA));
    }
    assert_ne!(of_the_interface, of_the_terminal);
    assert_ne!(of_the_interface, bold);
}

#[test]
fn centred_words_that_fit_stand_in_the_middle_of_their_place_at_each_scale() {
    let middle_of_the_place = PLACE_OF_A_BUTTON.x + PLACE_OF_A_BUTTON.width / 2.0;
    for scale in [1.0, 1.5] {
        let (first, last) =
            first_and_last_column(&on_a_button((WORDS_THAT_FIT, TextAlign::Center), scale));
        let middle_of_the_words = f32::midpoint(first, last) / scale;
        assert!(
            (middle_of_the_words - middle_of_the_place).abs() <= 1.0,
            "{middle_of_the_words} at {scale}"
        );

        let (at_the_left, _) =
            first_and_last_column(&on_a_button((WORDS_THAT_FIT, TextAlign::Start), scale));
        assert!(at_the_left / scale < PLACE_OF_A_BUTTON.x + 3.0, "{scale}");
    }
}

#[test]
fn words_at_the_right_that_fit_end_at_the_right_edge_of_their_place_at_each_scale() {
    let right_edge = PLACE_OF_A_BUTTON.x + PLACE_OF_A_BUTTON.width;
    for scale in [1.0, 1.5] {
        let (first, last) =
            first_and_last_column(&on_a_button((KEY_THAT_FITS, TextAlign::End), scale));

        let last = last / scale;
        assert!(
            (right_edge - 1.0..=right_edge).contains(&last),
            "{last} at {scale}"
        );
        assert!(first / scale > PLACE_OF_A_BUTTON.x + 3.0, "{first}");
    }
}

#[test]
fn words_that_do_not_fit_are_drawn_as_those_at_the_left_wherever_they_would_stand() {
    for words in [WORDS_THAT_DO_NOT_FIT, KEY_THAT_DOES_NOT_FIT] {
        let [centred, at_the_right, at_the_left] =
            [TextAlign::Center, TextAlign::End, TextAlign::Start]
                .map(|align| on_a_button((words, align), 1.0));
        assert_eq!(centred, at_the_left);
        assert_eq!(at_the_right, at_the_left);
        assert!(are_in(&at_the_left, PLACE_OF_A_BUTTON));
        let (first, _) = first_and_last_column(&at_the_left);
        assert!(first < PLACE_OF_A_BUTTON.x + 3.0, "{first}");
    }
}

#[test]
fn an_item_of_a_kind_that_is_not_drawn_leaves_the_others_as_they_are() {
    let items = vec![
        fill(Area { x: 100.0, ..AREA }),
        Item::PlaceOfTheInput(AREA),
        fill(Area { x: 200.0, ..AREA }),
    ];
    let sheet = Sheet::with(items);
    assert_eq!(sheet.color_at(100, 60), RED);
    assert_eq!(sheet.color_at(200, 60), RED);
    assert_eq!(sheet.ink().len(), 2 * 50 * 30);
}

fn reason_in(which: WindowOfHanji, window: Size) -> Sheet {
    let places = PlacesOfTheReason::in_the_window(which, window);
    Sheet::drawn_by(|session| draw_the_reason_of(MissingApp::HasNoFile, session, (places, 1.0)))
}

#[test]
fn the_quick_terminal_has_its_button_below_the_reason() {
    let sheet = reason_in(WindowOfHanji::QuickTerminal, SIZE);
    let ground = sheet.color_at(0, 0);
    let ink = sheet.places_apart_from(ground);
    let places = PlacesOfTheReason::in_the_window(WindowOfHanji::QuickTerminal, SIZE);
    let button = places.button.unwrap();
    let (in_the_button, above): (Vec<_>, Vec<_>) = ink
        .into_iter()
        .partition(|(_, row)| f32::from(*row) >= button.y);
    assert!(are_in(&above, places.text));
    assert!(are_in(&in_the_button, button));
    let area = f32::from(u16::try_from(in_the_button.len()).unwrap());
    assert!(area > button.width * button.height / 2.0);
    assert!(area < button.width * button.height);
}

#[test]
fn the_reason_of_a_missing_app_is_written_in_the_window() {
    let written_in = |window: Size| reason_in(WindowOfHanji::Main, window);
    let sheet = written_in(SIZE);
    let ground = sheet.color_at(0, 0);
    let middle = Area {
        x: 20.0,
        y: 60.0,
        width: 280.0,
        height: 80.0,
    };
    assert!(are_in(&sheet.places_apart_from(ground), middle));
    let elsewhere = written_in(Size::default());
    assert_ne!(
        elsewhere.places_apart_from(ground),
        sheet.places_apart_from(ground)
    );
}

#[test]
fn an_app_that_was_not_started_yet_leaves_the_window_empty() {
    let places = PlacesOfTheReason::in_the_window(WindowOfHanji::QuickTerminal, SIZE);
    let sheet = Sheet::drawn_by(|session| {
        draw_the_reason_of(MissingApp::WasNotStartedYet, session, (places, 1.0))
    });
    assert_eq!(sheet.places_apart_from(sheet.color_at(0, 0)), []);
}
