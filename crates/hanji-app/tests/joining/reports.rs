#![cfg(test)]

use std::fs;

use hanji_configuration::pipe::told::{Appearance, Told};
use hanji_protocol::holder::{Clipboard, FromHolder};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::screen::Mode;
use hanji_protocol::viewer::{Colours, FromViewer, Looking, Rgb};

use crate::pressed_keys::command;
use crate::world::{World, modes, tab, tabs, with_a_drawer};

const GOT: &str = "\u{1B}[I";
const LOST: &str = "\u{1B}[O";
const NUMBER_OF_THE_DEFAULT_CONFIGURATION: u32 = 1;

fn write_from(world: &mut World, terminal: u64) {
    world.holder.tell(&FromHolder::Clipboard(Clipboard {
        terminal: TerminalNumber(terminal),
        text: "안녕".to_owned(),
    }));
    world.settle();
}

pub fn colours(world: &World) -> Vec<Colours> {
    world
        .holder
        .heard
        .iter()
        .filter_map(|message| {
            if let FromViewer::Colours(colours) = message {
                Some(*colours)
            } else {
                None
            }
        })
        .collect()
}

fn grey(value: u8) -> Rgb {
    Rgb {
        red: value,
        green: value,
        blue: value,
    }
}

#[test]
fn the_focused_terminal_alone_writes_the_clipboard() {
    let mut world = World::of(vec![with_a_drawer(tab(1)), tab(2)]);
    write_from(&mut world, 10);
    assert_eq!(world.copied(), ["안녕"]);
    world.forget();
    for terminal in [11, 20] {
        write_from(&mut world, terminal);
    }
    world.press_and_let_go(command("2"));
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn no_program_writes_the_clipboard_while_another_app_is_active() {
    let mut world = World::of(tabs(1));
    world.change_the_window(|window| window.is_active = false);
    write_from(&mut world, 10);
    assert_eq!(world.copied(), [""; 0]);
}

#[test]
fn a_program_that_asks_learns_when_the_window_is_active() {
    let mut world = World::of(tabs(1));
    world.use_modes(10, modes(&[Mode::FocusIsReported]));
    world.forget();
    world.change_the_window(|window| window.is_active = false);
    assert_eq!(world.typed(10), LOST);
    world.change_the_window(|window| window.is_active = true);
    assert_eq!(world.typed(10), GOT);
}

#[test]
fn both_programs_learn_that_the_focus_moved() {
    let mut world = World::of(vec![with_a_drawer(tab(1)), tab(2)]);
    for terminal in [11, 20, 10] {
        world.use_modes(terminal, modes(&[Mode::FocusIsReported]));
    }
    world.press_and_let_go(command("2"));
    world.press_and_let_go(command("1"));
    world.forget();
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    assert_eq!(world.holder.typed_into(10), LOST.as_bytes());
    assert_eq!(world.typed(11), GOT);
    world.press_and_let_go(command("2"));
    assert_eq!(world.holder.typed_into(11), LOST.as_bytes());
}

#[test]
fn the_programs_of_both_tabs_learn_that_a_tab_is_shown_for_the_first_time() {
    let mut world = World::of(tabs(2));
    for terminal in [20, 10] {
        world.use_modes(terminal, modes(&[Mode::FocusIsReported]));
    }
    world.forget();
    world.press_and_let_go(command("2"));
    assert_eq!(world.holder.typed_into(10), LOST.as_bytes());
    assert_eq!(world.typed(20), GOT);
}

#[test]
fn a_program_that_did_not_ask_for_the_focus_gets_nothing() {
    let mut world = World::of(tabs(1));
    world.forget();
    world.change_the_window(|window| window.is_active = false);
    world.change_the_window(|window| window.is_active = true);
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_holder_learns_the_colours_and_each_change_of_them() {
    let mut world = World::of(tabs(1));
    let light = Colours {
        text: grey(0x01),
        background: grey(0xFE),
    };
    assert_eq!(colours(&world), [light]);
    world.forget();
    world.change_the_window(|window| window.appearance = Appearance::Dark);
    let dark = Colours {
        text: grey(0xEE),
        background: grey(0x10),
    };
    assert_eq!(colours(&world), [dark]);
}

#[test]
fn the_holder_learns_the_colours_of_a_new_configuration() {
    let mut world = World::of(tabs(1));
    world.forget();
    let folder = world.folder.join(".config/hanji");
    fs::create_dir_all(&folder).unwrap();
    let options = r##"(set-options! :light-colors (table :background "#303030"))"##;
    fs::write(folder.join("init.scm"), options).unwrap();
    for _ in 0..2 {
        world.tell(Told::Chosen(NUMBER_OF_THE_DEFAULT_CONFIGURATION));
    }
    let background = colours(&world).last().map(|colours| colours.background);
    assert_eq!(background, Some(grey(0x30)));
}

pub fn places_that_were_looked_at(world: &World) -> Vec<Looking> {
    let heard = world.holder.heard.iter();
    heard
        .filter_map(|message| {
            if let FromViewer::Looking(looking) = message {
                Some(*looking)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_holder_learns_which_tab_the_user_looks_at() {
    let mut world = World::of(tabs(2));
    world.press_and_let_go(command("2"));
    world.change_the_window(|window| window.is_active = false);
    world.change_the_window(|window| window.is_active = true);
    let wanted = [(1, true), (2, true), (2, false), (2, true)].map(|(tab, is_in_front)| Looking {
        tab: Some(TabNumber(tab)),
        is_in_front,
    });
    assert_eq!(places_that_were_looked_at(&world), wanted);
}
