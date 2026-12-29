#![cfg(test)]

use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::order::{FontOrder, Order};
use hanji_configuration::pipe::picture::{CursorForm, Item};
use hanji_configuration::pipe::shape::{Area, Color as DrawnColor};
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_protocol::look::{Attribute, Attributes, Color, Look};
use hanji_protocol::row::{Cell, Row, Style};

use super::opened::{
    SHELL, WHOLE_ROOM, hidden, holder_that_starts_the_shell, in_the_cell, show, shown, shown_with,
};
use crate::drawn::{cursors, labels, last_picture, opaque};
use crate::pressed_keys::{letter, with};
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World};

const PARTS_OF_THE_PERSON: &str = r#"
(define-part :window
  (lambda (view) (column (tab-bar) (agent-list) (text "안녕") (agent-terminal :grow 1))))"#;
const EVERY_OPTION_OF_A_TERMINAL: &str = r##"
(set-options!
  :font-families '("Menlo")
  :font-size 18
  :bright-bold #t
  :opacity 0.8
  :light-colors (table :background "#102030"
    :palette '("#000000" "#000001" "#000002" "#000003" "#000004" "#000005" "#000006" "#000007"
               "#000008" "#000009" "#00000a" "#00000b" "#00000c" "#00000d" "#00000e" "#00000f"))
  :cursor-shape :bar
  :cursor-blink #t
  :copy-on-select #f
  :option-key :characters)"##;
const BACKGROUND: DrawnColor = DrawnColor {
    alpha: 204,
    ..opaque(0x10, 0x20, 0x30)
};
const THE_BRIGHT_ONE_OF_THE_NAMED_COLOUR_1: DrawnColor = opaque(0, 0, 9);
const MILLISECONDS_OF_A_STEP: u64 = 250;
const STEPS_OF_A_BLINK: usize = 4;

fn fonts(world: &World) -> &FontOrder {
    let last = world.orders.iter().rev().find_map(|order| {
        if let Order::UseFonts(fonts) = order {
            Some(fonts)
        } else {
            None
        }
    });
    last.unwrap()
}

fn bold_word_in_the_named_colour_1() -> Row {
    let style = Style {
        look: Look {
            text: Color::OfThePalette(1),
            attributes: Attributes::default().with(Attribute::Bold),
            ..Look::default()
        },
        link: None,
    };
    let mut row = Row::default();
    for one in "word".chars() {
        row.add(Cell::OneCell(one), style);
    }
    row
}

fn draws_letters_in(world: &World, wanted: DrawnColor) -> bool {
    last_picture(world)
        .items
        .iter()
        .any(|item| matches!(item, Item::Cells { color, .. } if *color == wanted))
}

fn option_with_a() -> Key {
    Key {
        text: "å".to_owned(),
        ..with(letter("a"), &[Modifier::Option])
    }
}

#[test]
fn the_terminal_alone_is_drawn_over_the_whole_room() {
    let world = shown_with(PARTS_OF_THE_PERSON);

    assert_eq!(
        world.area_of_the_terminal(0),
        Area::at_the_origin(WHOLE_ROOM)
    );
    assert_eq!(world.labels(), [""; 0]);
}

#[test]
fn a_screen_reader_is_told_of_the_one_terminal_by_its_name() {
    let mut world = shown();
    world.show(SHELL, &["ls"]);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);

    let told = world.orders.iter().rev().find_map(|order| {
        if let Order::ShowElements(elements) = order {
            Some(elements)
        } else {
            None
        }
    });
    let terminals: Vec<&str> = told
        .unwrap()
        .iter()
        .filter(|element| matches!(element.kind, ElementKind::Terminal { .. }))
        .map(|element| element.label.as_str())
        .collect();
    assert_eq!(terminals, ["빠른 터미널"]);
}

#[test]
fn the_options_of_the_terminals_hold() {
    let mut world = hidden(holder_that_starts_the_shell(), EVERY_OPTION_OF_A_TERMINAL);
    show(&mut world);
    let given = fonts(&world);
    assert_eq!((given.size, given.families[0].as_str()), (18.0, "Menlo"));

    world.show_rows(SHELL, vec![bold_word_in_the_named_colour_1()]);
    assert_eq!(last_picture(&world).base, BACKGROUND);
    assert!(draws_letters_in(
        &world,
        THE_BRIGHT_ONE_OF_THE_NAMED_COLOUR_1
    ));

    let in_a_blink: Vec<Option<CursorForm>> = (0..STEPS_OF_A_BLINK)
        .map(|_| {
            world.wait(MILLISECONDS_OF_A_STEP);
            let cursors = cursors(last_picture(&world));
            cursors.first().map(|(_, form, _)| *form)
        })
        .collect();
    assert!(in_a_blink.contains(&Some(CursorForm::Bar)));
    assert!(in_a_blink.contains(&None));

    world.click(2, (in_the_cell(1, 0), &[]));
    assert_eq!(world.copied(), [""; 0]);
    world.press_and_let_go(option_with_a());
    assert_eq!(world.typed(SHELL), "å");
}

#[test]
fn files_that_were_broken_since_the_start_leave_the_options_and_are_told() {
    let mut world = hidden(
        holder_that_starts_the_shell(),
        "(set-options! :font-size 18)",
    );
    world.write_the_configuration_of_the_user("(set-options! :font-size 18)\n(set-options!");
    world.start_the_app_of_the_quick_terminal();
    world.begin_the_holder();
    world.forget();
    show(&mut world);

    assert_eq!(fonts(&world).size, 18.0);
    let drawn = labels(last_picture(&world));
    let names_the_place = |(_, text): &(Area, &str)| text.contains("init.scm:2");
    assert!(drawn.iter().any(names_the_place), "{drawn:?}");
}
