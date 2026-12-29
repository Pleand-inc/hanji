use hanji_app::drawing::scene::Situation;
use hanji_app::drawing::screen::Cursor;
use hanji_app::drawing::terminal::ShownTerminal;
use hanji_app::motion::Step;
use hanji_configuration::description::CursorOptions;
use hanji_configuration::description::CursorShape;
use hanji_configuration::pipe::picture::{CursorForm, Item};
use hanji_configuration::pipe::shape::Point;

use crate::world::{
    BACKGROUND, CURSOR, clusters, cursor_at, letters_in, point, situation, terminal_with_the_cursor,
};

fn cursor_in(items: &[Item]) -> Option<(Point, u8, CursorForm)> {
    items.iter().find_map(|item| {
        if let Item::Cursor {
            point, cells, form, ..
        } = item
        {
            Some((*point, *cells, *form))
        } else {
            None
        }
    })
}

fn form_of(terminal: &ShownTerminal, situation: &Situation) -> Option<CursorForm> {
    cursor_in(&terminal.items(situation)).map(|(.., form)| form)
}

fn with_the_options(shape: CursorShape, blinks: bool) -> Situation {
    Situation {
        cursor: CursorOptions { shape, blinks },
        ..situation()
    }
}

#[test]
fn the_shape_of_the_program_goes_before_that_of_the_description() {
    let described = with_the_options(CursorShape::Underline, false);
    let without_a_shape = terminal_with_the_cursor("a", cursor_at(0));
    assert_eq!(
        form_of(&without_a_shape, &described),
        Some(CursorForm::Underline)
    );
    let bar = Cursor {
        shape: Some(CursorShape::Bar),
        ..cursor_at(0)
    };
    assert_eq!(
        form_of(&terminal_with_the_cursor("a", bar), &described),
        Some(CursorForm::Bar)
    );
}

#[test]
fn a_block_on_a_syllable_covers_both_cells_and_shows_the_syllable() {
    for column in [1, 2] {
        let terminal = terminal_with_the_cursor("a한b", cursor_at(column));
        let items = terminal.items(&situation());
        assert_eq!(cursor_in(&items), Some((point(1, 0), 2, CursorForm::Block)));
        let last = letters_in(&items).pop();
        assert_eq!(last, Some((clusters(&[(0, 2, "한")]), BACKGROUND.opaque())));
    }
}

#[test]
fn the_cursor_has_its_color() {
    let items = terminal_with_the_cursor("a", cursor_at(0)).items(&situation());
    assert!(
        items
            .iter()
            .any(|item| matches!(item, Item::Cursor { color, .. } if *color == CURSOR.opaque()))
    );
}

#[test]
fn the_other_shapes_leave_the_syllable_below_them() {
    for shape in [CursorShape::Bar, CursorShape::Underline] {
        let cursor = Cursor {
            shape: Some(shape),
            ..cursor_at(0)
        };
        let items = terminal_with_the_cursor("한", cursor).items(&situation());
        assert!(matches!(cursor_in(&items), Some((_, 2, _))));
        assert_eq!(letters_in(&items).len(), 1);
    }
}

#[test]
fn the_cursor_is_an_outline_where_no_key_goes() {
    let terminal = terminal_with_the_cursor("a", cursor_at(0));
    let in_another_terminal = ShownTerminal {
        is_focused: false,
        ..terminal.clone()
    };
    let in_an_inactive_window = Situation {
        is_active: false,
        ..situation()
    };
    let below_a_question = Situation {
        a_question_or_field_takes_the_keys: true,
        ..situation()
    };
    let outline = Some(CursorForm::Outline);
    assert_eq!(form_of(&in_another_terminal, &situation()), outline);
    assert_eq!(form_of(&terminal, &in_an_inactive_window), outline);
    assert_eq!(form_of(&terminal, &below_a_question), outline);
    assert_eq!(form_of(&terminal, &situation()), Some(CursorForm::Block));
}

#[test]
fn a_hidden_cursor_and_one_of_a_lost_holder_are_not_drawn() {
    let hidden = Cursor {
        is_hidden: true,
        ..cursor_at(0)
    };
    assert_eq!(
        form_of(&terminal_with_the_cursor("a", hidden), &situation()),
        None
    );
    let lost = ShownTerminal {
        is_lost: true,
        ..terminal_with_the_cursor("a", cursor_at(0))
    };
    assert_eq!(form_of(&lost, &situation()), None);
}

#[test]
fn only_a_cursor_that_is_asked_to_blink_goes_between_two_blinks() {
    let between = Step {
        of_the_signs: 0,
        is_the_cursor_drawn: false,
    };
    let asked = [
        (None, false, true),
        (None, true, false),
        (Some(true), false, false),
        (Some(false), true, true),
    ];
    for (by_the_program, by_the_description, is_drawn) in asked {
        let cursor = Cursor {
            blinks: by_the_program,
            ..cursor_at(0)
        };
        let situation = Situation {
            step: between,
            ..with_the_options(CursorShape::Block, by_the_description)
        };
        let terminal = terminal_with_the_cursor("a", cursor);
        assert_eq!(form_of(&terminal, &situation).is_some(), is_drawn);
        assert_eq!(terminal.has_a_blinking_cursor(&situation), !is_drawn);
    }
}
