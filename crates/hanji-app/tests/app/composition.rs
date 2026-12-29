use hanji_app::drawing::composition::Composition;
use hanji_app::drawing::screen::Cursor;
use hanji_app::drawing::terminal::ShownTerminal;
use hanji_configuration::pipe::picture::{Item, LineKind};
use hanji_configuration::pipe::shape::Area;

use crate::world::{
    BACKGROUND, TEXT, cells, clusters, composing, cursor_at, fills_in, letters_in, lines_in,
    situation, terminal_with_the_cursor,
};

fn place_of_the_input(items: &[Item]) -> Option<Area> {
    items.iter().find_map(|item| {
        if let Item::PlaceOfTheInput(area) = item {
            Some(*area)
        } else {
            None
        }
    })
}

#[test]
fn a_composition_is_underlined_over_the_cells_from_the_cursor_on() {
    let terminal = terminal_with_the_cursor("abc", cursor_at(1));
    let items = composing(terminal, &[(2, "한")]).items(&situation());
    assert_eq!(fills_in(&items), [(cells(1, 0, 2), BACKGROUND.opaque())]);
    assert_eq!(
        letters_in(&items).pop(),
        Some((clusters(&[(0, 2, "한")]), TEXT.opaque()))
    );
    assert_eq!(lines_in(&items), [(LineKind::Straight, 2, TEXT.opaque())]);
    assert_eq!(place_of_the_input(&items), Some(cells(1, 0, 2)));
}

#[test]
fn a_composition_that_was_taken_back_leaves_the_text_as_before() {
    let terminal = terminal_with_the_cursor("abc", cursor_at(1));
    let before = terminal.items(&situation());
    assert_eq!(composing(terminal, &[]).items(&situation()), before);
}

#[test]
fn no_cursor_is_drawn_while_a_composition_is_open() {
    let terminal = terminal_with_the_cursor("abc", cursor_at(1));
    let draws_a_cursor = |letters: &[(u8, &str)]| {
        let items = composing(terminal.clone(), letters).items(&situation());
        items.iter().any(|item| matches!(item, Item::Cursor { .. }))
    };

    let before_while_and_after = [&[][..], &[(2, "한")], &[]].map(draws_a_cursor);

    assert_eq!(before_while_and_after, [true, false, true]);
}

#[test]
fn a_composition_is_shown_where_the_program_hides_its_cursor() {
    let hidden = Cursor {
        is_hidden: true,
        ..cursor_at(3)
    };
    let terminal = terminal_with_the_cursor("abc", hidden);
    let items = composing(terminal, &[(2, "ㅎ")]).items(&situation());
    assert_eq!(place_of_the_input(&items), Some(cells(3, 0, 2)));
    assert_eq!(lines_in(&items).len(), 1);
}

#[test]
fn a_composition_in_the_last_column_is_drawn_in_the_last_two() {
    let terminal = terminal_with_the_cursor("", cursor_at(79));
    let items = composing(terminal, &[(2, "ㅎ")]).items(&situation());
    assert_eq!(place_of_the_input(&items), Some(cells(78, 0, 2)));
}

#[test]
fn a_composition_longer_than_the_row_shows_its_end() {
    let mut composition = Composition::default();
    composition.push(2, "가");
    composition.push(2, "나");
    composition.push(2, "다");
    let placed = composition.placed_in_a_row_of(5, 0);
    assert_eq!((placed.column, placed.cells), (0, 4));
    assert_eq!(placed.clusters, clusters(&[(0, 2, "나"), (2, 2, "다")]));
}

#[test]
fn the_place_of_the_input_is_the_cell_of_the_cursor_without_a_composition() {
    let items = terminal_with_the_cursor("abc", cursor_at(2)).items(&situation());
    assert_eq!(place_of_the_input(&items), Some(cells(2, 0, 1)));
}

#[test]
fn only_the_focused_terminal_tells_the_place_of_the_input() {
    let unfocused = ShownTerminal {
        is_focused: false,
        ..terminal_with_the_cursor("abc", cursor_at(2))
    };
    assert_eq!(place_of_the_input(&unfocused.items(&situation())), None);
}
