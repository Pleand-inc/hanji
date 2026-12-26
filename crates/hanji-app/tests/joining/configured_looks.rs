#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{CursorForm, Item, Picture};
use hanji_configuration::pipe::shape::Color as DrawnColor;
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::terminal::colors::Rgb;
use hanji_protocol::look::{Color, Look};
use hanji_protocol::row::{Cell, Row, Style};

use crate::configurations::{save, that_reads_again};
use crate::pressed_keys::{letter, with};
use crate::world::{World, cell, row_of, tabs};

const TEXT: Rgb = Rgb::new(0x11, 0x22, 0x33);
const BACKGROUND: Rgb = Rgb::new(0x44, 0x55, 0x66);
const CURSOR: Rgb = Rgb::new(0x77, 0x88, 0x99);
const SELECTION: Rgb = Rgb::new(0xAA, 0xBB, 0xCC);
const MILLISECONDS_OF_A_STEP: u64 = 250;
const STEPS_OF_A_BLINK: usize = 4;

fn configured_with(options: &str) -> World {
    let mut world = that_reads_again(tabs(1));
    save(&mut world, &format!("(set-options! {options})"));
    world.cursor = (5, 0);
    world
}

fn written(color: Rgb) -> String {
    format!(
        "\"#{:02x}{:02x}{:02x}\"",
        color.red, color.green, color.blue
    )
}

pub fn last_picture(world: &World) -> &Picture {
    let last = world.orders.iter().rev().find_map(|order| {
        if let Order::Draw { picture, .. } = order {
            Some(picture)
        } else {
            None
        }
    });
    last.unwrap()
}

fn cursor(world: &World) -> Option<(CursorForm, DrawnColor)> {
    last_picture(world).items.iter().find_map(|item| {
        if let Item::Cursor { form, color, .. } = item {
            Some((*form, *color))
        } else {
            None
        }
    })
}

fn colors_of_the_letters(world: &World) -> Vec<DrawnColor> {
    let items = last_picture(world).items.iter();
    items
        .filter_map(|item| {
            if let Item::Cells { color, .. } = item {
                Some(*color)
            } else {
                None
            }
        })
        .collect()
}

fn has_a_fill_of(world: &World, wanted: Rgb) -> bool {
    last_picture(world)
        .items
        .iter()
        .any(|item| matches!(item, Item::Fill { color, .. } if *color == wanted.opaque()))
}

fn select_the_first_word(world: &mut World) {
    world.press_at(1, (cell(0, 0), &[]));
    world.drag_to((cell(3, 0), &[]));
    world.let_go_at(1, (cell(3, 0), &[]));
}

fn row_in_each_of(palette: &[Rgb]) -> Row {
    let mut row = Row::default();
    for (number, _) in (0..).zip(palette) {
        let look = Look {
            text: Color::OfThePalette(number),
            ..Look::default()
        };
        row.add(Cell::OneCell('n'), Style { look, link: None });
    }
    row
}

#[test]
fn the_terminals_are_drawn_with_the_fonts_and_the_colours_of_the_file() {
    let palette: Vec<Rgb> = (0..16).map(|number| Rgb::new(number, 0xA0, 0x10)).collect();
    let named: Vec<String> = palette.iter().copied().map(written).collect();
    let [text, background, of_the_cursor, selection] =
        [TEXT, BACKGROUND, CURSOR, SELECTION].map(written);

    let mut world = configured_with(&format!(
        ":font-families '(\"Hack\" \"Menlo\") :font-size 16 :opacity 0.8
         :light-colors (table :foreground {text} :background {background} :cursor {of_the_cursor}
                              :selection {selection} :palette (list {}))",
        named.join(" ")
    ));
    world.show_rows(10, vec![row_of("text"), row_in_each_of(&palette)]);
    select_the_first_word(&mut world);

    let fonts = world.orders.iter().rev().find_map(|order| {
        if let Order::UseFonts(fonts) = order {
            Some((fonts.families.clone(), fonts.size))
        } else {
            None
        }
    });
    assert_eq!(
        fonts,
        Some((vec!["Hack".to_owned(), "Menlo".to_owned()], 16.0))
    );
    let four_fifths_opaque = DrawnColor {
        alpha: 204,
        ..BACKGROUND.opaque()
    };
    assert_eq!(last_picture(&world).base, four_fifths_opaque);
    assert_eq!(cursor(&world).unwrap().1, CURSOR.opaque());
    assert!(has_a_fill_of(&world, SELECTION));
    let drawn = colors_of_the_letters(&world);
    for color in [TEXT].iter().chain(&palette) {
        assert!(drawn.contains(&color.opaque()), "{color:?}");
    }
}

fn option_with_g() -> Key {
    Key {
        text: "©".to_owned(),
        ..with(letter("g"), &[Modifier::Option])
    }
}

fn cursors_in_a_blink(world: &mut World) -> Vec<Option<CursorForm>> {
    (0..STEPS_OF_A_BLINK)
        .map(|_| {
            world.wait(MILLISECONDS_OF_A_STEP);
            cursor(world).map(|(form, _)| form)
        })
        .collect()
}

fn option_goes_as_alt(world: &World) -> Option<bool> {
    world.orders.iter().rev().find_map(|order| {
        if let Order::UseKeyRules(rules) = order {
            Some(rules.option_is_alt)
        } else {
            None
        }
    })
}

#[test]
fn a_bar_blinks_a_selection_stays_uncopied_and_option_types_the_character_of_macos() {
    let mut world = configured_with(
        ":cursor-shape :bar :cursor-blink #t :copy-on-select #f :option-key :characters",
    );
    world.show(10, &["text"]);
    world.forget_the_messages();

    world.press_and_let_go(option_with_g());
    assert_eq!(world.typed(10), "©");
    assert_eq!(option_goes_as_alt(&world), Some(false));

    let seen = cursors_in_a_blink(&mut world);
    assert!(seen.contains(&Some(CursorForm::Bar)), "{seen:?}");
    assert!(seen.contains(&None), "{seen:?}");

    select_the_first_word(&mut world);
    assert!(has_a_selection(&world));
    assert_eq!(world.copied(), [""; 0]);
}

fn has_a_selection(world: &World) -> bool {
    world.session.app.scene.terminals[0].selection.is_some()
}

#[test]
fn a_block_or_a_line_stands_still_a_selection_is_copied_and_option_is_alt() {
    for (word, form) in [
        (":block", CursorForm::Block),
        (":underline", CursorForm::Underline),
    ] {
        let mut world = configured_with(&format!(
            ":cursor-shape {word} :cursor-blink #f :copy-on-select #t :option-key :alt"
        ));
        world.show(10, &["text"]);
        world.forget_the_messages();

        world.press_and_let_go(option_with_g());
        assert_eq!(world.typed(10), "\u{1B}g");
        assert_eq!(option_goes_as_alt(&world), Some(true));

        assert_eq!(
            cursors_in_a_blink(&mut world),
            [Some(form); STEPS_OF_A_BLINK]
        );

        select_the_first_word(&mut world);
        assert_eq!(world.copied(), ["text"]);
    }
}
