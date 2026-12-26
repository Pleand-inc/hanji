#![cfg(test)]

use hanji_app::contents::copying::{CopyStep, Copying, Failure};
use hanji_app::contents::text::{Position, Span};
use hanji_app::contents::{Contents, modes_that_no_program_set};
use hanji_app::drawing::terminal::Selection;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::numbers::{Numbering, RequestNumber, Size, TerminalNumber};
use hanji_protocol::row::{Cell, FurtherPoints, Row, Style};
use hanji_protocol::screen::{ChangedRow, Cursor, CursorShape, History, Screen, ScreenInUse};
use hanji_protocol::tabs::Tab;
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::{HolderOfATest, sequence};
use crate::pressed_keys::{command, letter};
use crate::world::{
    COLUMNS, ROWS, World, cell, no_modes, row_of, tab, tabs, with_a_drawer, wrapped,
};

const SHIFT: &[Modifier] = &[Modifier::Shift];

fn selection(world: &World) -> Option<Selection> {
    world.session.app.scene.terminals[0].selection
}

fn asks_for_history(world: &World) -> bool {
    world
        .holder
        .heard
        .iter()
        .any(|message| matches!(message, FromViewer::ReadHistory(_)))
}

fn from_to((row, column): (u16, u16), (last_row, end): (u16, u16)) -> Selection {
    Selection {
        start: CellPlace { row, column },
        end: CellPlace {
            row: last_row,
            column: end,
        },
    }
}

fn drag(world: &mut World, start: Point, end: Point) {
    world.press_at(1, (start, &[]));
    world.drag_to((end, &[]));
    world.let_go_at(1, (end, &[]));
}

fn with_rows(rows: Vec<Row>) -> World {
    let mut world = World::of(tabs(1));
    world.show_rows(10, rows);
    world.forget();
    world
}

#[test]
fn a_drag_onto_the_first_half_of_a_syllable_selects_the_whole_of_it() {
    let mut world = with_rows(vec![row_of("a한b")]);
    drag(&mut world, cell(0, 0), cell(1, 0));
    assert_eq!(selection(&world), Some(from_to((0, 0), (0, 3))));
    assert_eq!(world.copied(), ["a한"]);
}

#[test]
fn a_move_inside_the_cell_of_the_press_selects_nothing() {
    let mut world = with_rows(vec![row_of("abc")]);
    let start = cell(1, 0);
    let beside = Point {
        x: start.x + 1.0,
        ..start
    };
    drag(&mut world, start, beside);
    assert_eq!(selection(&world), None);
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn a_double_click_selects_a_word_with_its_marks() {
    let cases = [
        ("see ~/work/src/main.rs, then", 12, "~/work/src/main.rs"),
        ("scp ada@mac-2:~/작업_1 .", 17, "ada@mac-2:~/작업_1"),
    ];
    for (text, column, word) in cases {
        let mut world = with_rows(vec![row_of(text)]);
        world.click(2, (cell(column, 0), &[]));
        assert_eq!(world.copied(), [word]);
    }
}

#[test]
fn a_double_click_selects_a_word_over_the_rows_that_it_wraps_over() {
    let first = format!("{}/work", "a".repeat(55));
    let mut world = with_rows(vec![wrapped(&first), row_of("/src then")]);
    world.click(2, (cell(3, 0), &[]));
    assert_eq!(world.copied(), [format!("{first}/src")]);
}

#[test]
fn a_double_click_on_a_blank_or_a_bracket_selects_nothing() {
    let mut world = with_rows(vec![row_of("a (b)")]);
    for column in [1, 2] {
        world.click(2, (cell(column, 0), &[]));
        assert_eq!(selection(&world), None);
    }
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn a_triple_click_selects_a_line_with_its_wrapped_rows() {
    let full = "b".repeat(usize::from(COLUMNS));
    let mut world = with_rows(vec![
        row_of("before"),
        wrapped(&full),
        wrapped(&full),
        row_of("end"),
        row_of("after"),
    ]);
    world.click(3, (cell(5, 2), &[]));
    assert_eq!(world.copied(), [format!("{full}{full}end")]);
}

#[test]
fn a_click_with_shift_moves_the_end_of_the_selection() {
    let rows = ["", "", "", "the word", "", "", "abcdef"];
    let mut world = with_rows(rows.iter().map(|text| row_of(text)).collect());
    world.click(1, (cell(2, 6), SHIFT));
    assert_eq!(selection(&world), None);
    assert_eq!(world.copied(), [""; 0]);
    world.click(2, (cell(5, 3), &[]));
    world.click(1, (cell(2, 6), SHIFT));
    assert_eq!(selection(&world), Some(from_to((3, 4), (6, 3))));
    assert_eq!(world.copied().last(), Some(&"word\n\n\nabc"));
}

#[test]
fn a_drag_held_above_the_first_row_scrolls_back_and_one_below_comes_back() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    let above = Point { x: 250.0, y: 5.0 };
    world.press_at(1, (cell(3, 5), &[]));
    world.drag_to((above, &[]));
    for _ in 0..50 {
        world.wait(50);
    }
    assert_eq!(world.rows_shown(0)[0], "row 150");
    assert_eq!(selection(&world).unwrap().start.row, 0);
    let below = Point { x: 250.0, y: 610.0 };
    world.drag_to((below, &[]));
    for _ in 0..60 {
        world.wait(50);
    }
    assert_eq!(world.rows_shown(0)[0], "row 200");
    assert_eq!(selection(&world).unwrap().end.row, ROWS - 1);
}

#[test]
fn a_selection_moves_with_its_text_and_stays_while_the_user_types() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 0);
    world.click(3, (cell(1, 15), &[]));
    world.press_and_let_go(letter("a"));
    world.write_numbered_rows(10, 10);
    let end = COLUMNS.min(6);
    assert_eq!(selection(&world), Some(from_to((5, 0), (5, end))));
}

#[test]
fn a_selection_ends_when_the_program_writes_over_it() {
    let mut world = with_rows(vec![row_of("word"), row_of("other")]);
    world.click(2, (cell(1, 0), &[]));
    world.show(10, &["word", "changed"]);
    assert!(selection(&world).is_some());
    world.show(10, &["wort"]);
    assert_eq!(selection(&world), None);
}

#[test]
fn a_held_drag_goes_on_over_the_text_that_the_program_writes_under_it() {
    let mut world = with_rows(vec![row_of("one two")]);
    world.press_at(1, (cell(0, 0), &[]));
    world.drag_to((cell(6, 0), &[]));
    world.show(10, &["six ten"]);
    assert_eq!(selection(&world), Some(from_to((0, 0), (0, 7))));
    world.let_go_at(1, (cell(6, 0), &[]));
    assert_eq!(selection(&world), Some(from_to((0, 0), (0, 7))));
    assert_eq!(world.copied(), ["six ten"]);
}

#[test]
fn a_held_drag_by_words_takes_the_words_that_the_program_writes_under_it() {
    let mut world = with_rows(vec![row_of("one two")]);
    world.press_at(2, (cell(0, 0), &[]));
    world.drag_to((cell(4, 0), &[]));
    world.show(10, &["longer words"]);
    assert_eq!(selection(&world), Some(from_to((0, 0), (0, 6))));
    world.drag_to((cell(8, 0), &[]));
    world.let_go_at(2, (cell(8, 0), &[]));
    assert_eq!(world.copied(), ["longer words"]);
}

#[test]
fn a_selection_ends_when_its_row_cannot_be_found_again() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 0);
    world.click(2, (cell(1, 0), &[]));
    world.numbering = 2;
    world.write_numbered_rows(10, 0);
    assert_eq!(selection(&world), None);

    world.click(2, (cell(1, 0), &[]));
    world.holder.number_of_the_oldest_row = 90;
    world.write_numbered_rows(10, 100);
    world.write_numbered_rows(10, 200);
    drag(&mut world, cell(0, 9), cell(1, 9));
    assert_eq!(world.copied().last(), Some(&"ro"));

    let screen = world.screen_of(10, Vec::new());
    world.show_the_screen(Screen {
        size: Size {
            columns: 50,
            rows: ROWS,
        },
        ..screen
    });
    assert_eq!(selection(&world), None);
}

#[test]
fn a_selection_ends_when_the_other_screen_or_another_tab_is_shown() {
    let goes_to_the_alternate_screen: fn(&mut World) = |world| {
        world.use_the_alternate_screen(10, (no_modes(), &["word"]));
    };
    let goes_back_to_the_main_screen: fn(&mut World) = |world| world.show(10, &["word"]);
    let shows_another_tab_and_comes_back: fn(&mut World) = |world| {
        world.press_and_let_go(command("2"));
        world.press_and_let_go(command("1"));
    };
    let mut world = World::of(tabs(2));
    world.show(10, &["word"]);
    for leaves in [
        goes_to_the_alternate_screen,
        goes_back_to_the_main_screen,
        shows_another_tab_and_comes_back,
    ] {
        world.click(2, (cell(1, 0), &[]));
        assert_eq!(selection(&world), Some(from_to((0, 0), (0, 4))));
        leaves(&mut world);
        assert_eq!(world.rows_shown(0)[0], "word");
        assert_eq!(selection(&world), None);
    }
}

#[test]
fn a_selection_in_the_drawer_ends_when_the_drawer_closes() {
    let open = with_a_drawer(tab(1));
    let closed = Tab {
        drawer_is_open: false,
        ..open.clone()
    };
    let mut world = World::of(vec![open.clone()]);
    world.show(11, &["word"]);
    let in_the_drawer = world.in_the_drawer(1, 0);
    world.click(2, (in_the_drawer, &[]));
    assert_eq!(world.copied(), ["word"]);
    world.forget();
    world.tell_the_tabs(vec![closed]);
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), [""; 0]);
    world.tell_the_tabs(vec![open]);
    assert_eq!(world.session.app.scene.terminals[1].selection, None);
}

#[test]
fn a_selection_outside_the_view_lasts_until_its_row_left_the_history() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 0);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    world.write_numbered_rows(10, 100);
    world.write_numbered_rows(10, 200);
    assert!(!asks_for_history(&world));
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), ["row"]);
    world.forget();
    world.holder.number_of_the_oldest_row = 90;
    world.write_numbered_rows(10, 300);
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn a_click_ends_the_selection_and_leaves_the_clipboard() {
    let mut world = with_rows(vec![row_of("word")]);
    world.click(2, (cell(1, 0), &[]));
    world.forget();
    world.click(1, (cell(20, 4), &[]));
    assert_eq!(selection(&world), None);
    assert_eq!(world.copied(), [""; 0]);
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn the_window_has_the_selection_of_one_terminal() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    world.show(10, &["above"]);
    let mut screen = world.screen_of(11, vec![row_of("below")]);
    screen.size.rows = 5;
    world.show_the_screen(screen);
    world.click(2, (cell(1, 0), &[]));
    let area = world.session.app.scene.terminals[1].area;
    let in_the_drawer = Point {
        x: area.x + 15.0,
        y: area.y + 10.0,
    };
    world.click(2, (in_the_drawer, &[]));
    assert_eq!(selection(&world), None);
    assert!(world.session.app.scene.terminals[1].selection.is_some());
    world.forget();
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), ["below"]);
}

#[test]
fn a_copy_joins_wrapped_rows_and_leaves_out_the_blanks_at_the_end() {
    let full = "c".repeat(usize::from(COLUMNS));
    let mut world = with_rows(vec![
        wrapped(&full),
        row_of("de"),
        row_of("ab   "),
        row_of("a       b"),
    ]);
    drag(&mut world, cell(0, 0), cell(8, 3));
    assert_eq!(world.copied(), [format!("{full}de\nab\na       b")]);
}

#[test]
fn a_copy_keeps_the_points_of_decomposed_hangul() {
    let mut row = Row::default();
    row.add(Cell::FirstOfTwo('\u{1112}'), Style::default());
    row.add(Cell::SecondOfTwo, Style::default());
    row.further_points.push(FurtherPoints {
        column: 0,
        points: vec!['\u{1161}', '\u{11AB}'],
    });
    let mut world = with_rows(vec![row]);
    drag(&mut world, cell(0, 0), cell(1, 0));
    world.click(3, (cell(0, 0), &[]));
    assert_eq!(world.copied().last(), Some(&"\u{1112}\u{1161}\u{11AB}"));
}

#[test]
fn the_end_of_a_selection_copies_nothing_when_the_description_turns_it_off() {
    let holder = HolderOfATest::with(tabs(1));
    let mut world = World::with(holder, "(set-options! :copy-on-select #f)");
    world.show(10, &["word"]);
    drag(&mut world, cell(0, 0), cell(3, 0));
    assert_eq!(world.copied(), [""; 0]);
    assert!(selection(&world).is_some());
    world.press_and_let_go(command("c"));
    assert_eq!(world.copied(), ["word"]);
}

fn contents_after(rows_of_the_history: u64) -> Contents {
    let mut contents = Contents::default();
    contents.take(Screen {
        terminal: TerminalNumber(10),
        sequence: sequence(1),
        size: Size {
            columns: 1_000,
            rows: 1,
        },
        in_use: ScreenInUse::Main {
            number_of_the_oldest_row: 0,
            number_of_the_first_row: rows_of_the_history,
        },
        numbering: Numbering(1),
        cursor: Cursor {
            row: 0,
            column: 0,
            is_shown: true,
            shape: CursorShape::OfTheViewer,
            blinks: None,
        },
        modes: modes_that_no_program_set(),
        rows: vec![ChangedRow {
            place: 0,
            row: row_of("e"),
        }],
        more_follows: false,
    });
    contents
}

fn copy_of_rows_with_999_bytes(rows: u64, last_letters: u16) -> Result<CopyStep, Failure> {
    let span = Span {
        start: Position::default(),
        end: Position {
            row: rows,
            column: last_letters,
        },
    };
    let contents = contents_after(rows + 1);
    let mut copying = Copying::of(span, (TerminalNumber(10), &contents)).unwrap();
    let row = row_of(&"a".repeat(999));
    let mut request = 0;
    loop {
        match copying.next_step()? {
            CopyStep::Reads(wanted) => {
                request += 1;
                copying.note_that_it_asked(RequestNumber(request));
                copying.take(&History {
                    request: RequestNumber(request),
                    numbering: wanted.numbering,
                    number_of_the_oldest_row: 0,
                    number_of_the_first_row: wanted.first_row,
                    rows: vec![row.clone(); usize::try_from(wanted.count).unwrap()],
                    more_follows: false,
                });
            }
            step @ (CopyStep::Copied(_) | CopyStep::Waits) => return Ok(step),
        }
    }
}

#[test]
fn a_copy_holds_at_most_8_000_000_bytes() {
    let Ok(CopyStep::Copied(text)) = copy_of_rows_with_999_bytes(7_999, 999) else {
        panic!("the copy was refused");
    };
    assert_eq!(text.len(), 7_999_999);
    let Ok(CopyStep::Copied(largest)) = copy_of_rows_with_999_bytes(8_000, 0) else {
        panic!("the largest copy was refused");
    };
    assert_eq!(largest, format!("{}\n", "a".repeat(999)).repeat(8_000));
    let over = copy_of_rows_with_999_bytes(8_000, 1);
    assert_eq!(over, Err(Failure::TooLarge));
}

#[test]
fn a_copy_whose_rows_do_not_come_is_not_made() {
    let mut world = World::of(tabs(1));
    world.write_numbered_rows(10, 200);
    world.holder.answers_a_read = false;
    world.turn_the_wheel(150.0, (cell(1, 1), &[]));
    world.click(1, (cell(1, 1), &[]));
    world.press_at(1, (cell(1, 1), &[]));
    world.drag_to((cell(3, 9), &[]));
    world.let_go_at(1, (cell(3, 9), &[]));
    assert_eq!(world.copied(), [""; 0]);
    world.end_the_holder();
    assert_eq!(world.copied(), [""; 0]);
    let sentence = "글을 모두 불러오지 못해서 복사하지 못했어요. 다시 복사해 주세요";
    assert_eq!(world.notice(), Some(sentence));
}
