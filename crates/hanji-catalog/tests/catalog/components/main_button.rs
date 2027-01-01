#![cfg(test)]

use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, color, drawn, order};

const NODE: &str = "(column (main-button \"시작\" 'start-in-chosen-folder look))";

#[test]
fn the_button_that_starts_has_the_accent_and_its_word_in_the_middle() {
    let drawn = drawn(NODE, (440, 60), Appearance::Light);
    let [_, button, words] = <[Drawn; 3]>::try_from(drawn).unwrap();

    assert_eq!(button.area, area((0.0, 0.0), (440.0, 40.0)));
    let style = &button.node.style;
    assert_near(style.radius, 10.0);
    assert_eq!(style.background, Some(color(0x2f_6bdb)));
    assert_eq!(style.hover_background, Some(color(0x22_58c4)));
    assert_eq!(style.pressed_background, Some(color(0x1a_47a1)));
    assert_eq!(button.node.label.as_deref(), Some("시작"));
    let clicked = order("start-in-chosen-folder", None);
    assert_eq!(button.node.on_click, Some(clicked));
    let text = words.text();
    assert_eq!((text.text.as_str(), text.size), ("시작", 14.0));
    assert_eq!(text.color, Some(color(0xff_ffff)));
    assert!(text.is_bold);
    assert_eq!(text.align, TextAlign::Center);
    assert_eq!((words.area.x, words.area.width), (0.0, 440.0));
    assert_near(words.middle_of_the_height(), 20.0);
}
