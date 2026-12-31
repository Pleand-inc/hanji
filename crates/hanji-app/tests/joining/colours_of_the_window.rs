#![cfg(test)]

use hanji_configuration::pipe::picture::{CursorForm, Item};
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::pipe::told::Appearance;
use hanji_protocol::answer::Records;
use hanji_protocol::holder::FromHolder;

use crate::drawn::{
    LIST_THAT_MARKS_THE_SHOWN_TAB, area, cursors, described, fills_of, last_picture, opaque,
};
use crate::world::{World, cell, tabs};

const COLOURED_WINDOW: &str = r##"
(let ((color (lambda (light dark) (if (eq? (get view :appearance) :light) light dark))))
  (column
    (tab-bar :height 30 :background (color "#d0d0d0" "#202020"))
    (row :grow 1
      (agent-list :width 200 :background (color "#e0e0e0" "#303030"))
      (agent-terminal :grow 1))))"##;
const COLOURS: &str = r##"
(set-options!
  :light-colors (table :background "#fefefe" :foreground "#010101"
                       :cursor "#ff8800" :selection "#3c3c78")
  :dark-colors (table :background "#101010" :foreground "#eeeeee"))"##;
const OPACITY: &str = "(set-options! :opacity 0.78)";
const OPACITY_AS_A_BYTE: u8 = 199;

fn tab_bar() -> Area {
    area((0.0, 0.0), (800.0, 30.0))
}

fn agent_list() -> Area {
    area((0.0, 30.0), (200.0, 570.0))
}

fn coloured(more: &str) -> World {
    let options = format!("{COLOURS}\n{more}");
    let parts = [COLOURED_WINDOW, "(row)", LIST_THAT_MARKS_THE_SHOWN_TAB];
    described((tabs(2), &options), parts)
}

#[test]
fn all_but_the_default_background_is_opaque_in_a_window_that_lets_the_desktop_through() {
    let mut world = coloured(OPACITY);
    world.cursor = (1, 0);
    world.show(10, &["word"]);
    world.click(2, (cell(1, 0), &[]));
    world.holder.tell(&FromHolder::Records(Records::NotSaved));
    world.settle();
    let picture = last_picture(&world);
    let base = Color {
        alpha: OPACITY_AS_A_BYTE,
        ..opaque(0xfe, 0xfe, 0xfe)
    };
    assert_eq!(picture.base, base);
    let text = opaque(1, 1, 1);
    let selection = area((200.0, 30.0), (40.0, 20.0));
    let notice = world.area_of_the_notice().unwrap();
    for (place, color) in [
        (selection, opaque(0x3c, 0x3c, 0x78)),
        (notice, text),
        (tab_bar(), opaque(0xd0, 0xd0, 0xd0)),
        (agent_list(), opaque(0xe0, 0xe0, 0xe0)),
    ] {
        assert_eq!(fills_of(picture, place), [color], "{place:?}");
    }
    let colors: Vec<Color> = cursors(picture).iter().map(|held| held.2).collect();
    assert_eq!(colors, [opaque(0xff, 0x88, 0)]);
    let letters_of_the_notice = picture.items.iter().rev().find_map(|item| {
        if let Item::Label { color, .. } = item {
            Some(*color)
        } else {
            None
        }
    });
    assert_eq!(letters_of_the_notice, Some(opaque(0xfe, 0xfe, 0xfe)));
}

#[test]
fn the_terminals_the_list_and_the_tab_bar_follow_the_appearance() {
    let mut world = coloured("");
    world.show(10, &["word"]);
    for (appearance, [base, bar, list]) in [
        (Appearance::Dark, [0x10, 0x20, 0x30]),
        (Appearance::Light, [0xfe, 0xd0, 0xe0]),
    ] {
        world.change_the_window(|window| window.appearance = appearance);
        let picture = last_picture(&world);
        assert_eq!(picture.base, opaque(base, base, base));
        assert_eq!(fills_of(picture, tab_bar()), [opaque(bar, bar, bar)]);
        assert_eq!(fills_of(picture, agent_list()), [opaque(list, list, list)]);
    }
}

#[test]
fn the_cursor_is_an_outline_while_another_app_is_active() {
    let mut world = World::of(tabs(1));
    world.show(10, &["word"]);
    for (is_active, form) in [
        (true, CursorForm::Block),
        (false, CursorForm::Outline),
        (true, CursorForm::Block),
    ] {
        world.change_the_window(|window| window.is_active = is_active);
        let picture = last_picture(&world);
        let forms: Vec<CursorForm> = cursors(picture).iter().map(|held| held.1).collect();
        assert_eq!(forms, [form], "{is_active}");
    }
}
