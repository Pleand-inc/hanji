#![cfg(test)]

use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, color, drawn, order};

const NODE: &str = "(row :align :start
  ((small-button \"▾\" \"다른 폴더에서 새 탭 열기\" 'open-folders) look))";

#[test]
fn the_button_for_another_folder_shows_a_sign_and_is_read_by_its_words() {
    let drawn = drawn(NODE, (100, 40), Appearance::Light);
    let [_, button, sign] = <[Drawn; 3]>::try_from(drawn).unwrap();

    assert_eq!(button.area, area((0.0, 0.0), (28.0, 32.0)));
    let style = &button.node.style;
    assert_near(style.radius, 6.0);
    assert_eq!(style.background, None);
    assert_eq!(style.hover_background, Some(color(0xde_dee4)));
    assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
    let label = button.node.label.as_deref();
    assert_eq!(label, Some("다른 폴더에서 새 탭 열기"));
    assert_eq!(button.node.on_click, Some(order("open-folders", None)));
    let text = sign.text();
    assert_eq!((text.text.as_str(), text.size), ("▾", 12.0));
    assert_eq!(text.color, Some(color(0x55_555c)));
    assert_eq!(text.align, TextAlign::Center);
    assert_eq!((sign.area.x, sign.area.width), (0.0, 28.0));
    assert_near(sign.middle_of_the_height(), 16.0);
}
