#![cfg(test)]

use hanji_configuration::pipe::picture::{Item, TextLook};
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;

use crate::drawn::{PLAIN_WINDOW, described, last_picture, opaque};
use crate::world::{World, tabs};

const COLOURS: &str = r##"
(set-options!
  :light-colors (table :background "#fefefe" :foreground "#010101")
  :dark-colors (table :background "#101010" :foreground "#eeeeee"))"##;

fn looks_of(world: &World, wanted: &str) -> Vec<(TextLook, Color)> {
    last_picture(world)
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Label {
                look, color, text, ..
            } = item
            {
                (text == wanted).then_some((*look, *color))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_text_without_properties_follows_the_dark_appearance_at_13_points() {
    let parts = [PLAIN_WINDOW, "(row)", "(text \"a\")"];
    let mut world = described((tabs(1), COLOURS), parts);

    world.change_the_window(|window| window.appearance = Appearance::Dark);

    let look = TextLook {
        is_in_the_font_of_the_terminal: false,
        is_bold: false,
        size: 13.0,
    };
    assert_eq!(looks_of(&world, "a"), [(look, opaque(0xee, 0xee, 0xee))]);
}
