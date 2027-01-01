#![cfg(test)]

use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order, shipped_with_the_node,
};

const PLACE_AROUND: (u16, u16) = (100, 40);

fn node_of(words: &str, command: &str) -> String {
    format!("(row :align :start (button-of \"{words}\" '{command} look))")
}

fn button(words: &str, command: &str) -> [Drawn; 2] {
    let drawn = drawn(&node_of(words, command), PLACE_AROUND, Appearance::Light);
    let [_, button, text] = <[Drawn; 3]>::try_from(drawn).unwrap();
    [button, text]
}

#[test]
fn the_button_has_its_size_its_look_and_its_command() {
    let [button, words] = button("새 탭", "new-tab");

    assert_eq!(button.area, area((0.0, 0.0), (56.0, 28.0)));
    let style = &button.node.style;
    assert_eq!((style.radius, style.background), (6.0, None));
    assert_eq!(style.borders.around, Some(color(0xcf_cfd6)));
    assert_eq!(style.hover_background, Some(color(0xde_dee4)));
    assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
    assert_eq!(button.node.on_click, Some(order("new-tab", None)));
    let text = words.text();
    assert_eq!((text.text.as_str(), text.size), ("새 탭", 12.0));
    assert_eq!(text.color, Some(color(0x1d_1d1f)));
    assert_eq!((words.area.x, words.area.width), (4.0, 48.0));
    assert_near(words.middle_of_the_height(), 14.0);
    assert_eq!(text.align, TextAlign::Center);
}

#[test]
fn a_button_with_other_words_runs_its_own_command() {
    let [button, words] = button("닫기", "close-tab");

    assert_eq!(words.text().text, "닫기");
    assert_eq!(button.node.on_click, Some(order("close-tab", None)));
}

#[test]
fn a_button_of_a_setting_is_read_with_the_name_of_the_setting_and_shows_its_words_alone() {
    for (function, label) in [
        (
            "(button-of-setting \"새 탭의 폴더\")",
            "새 탭의 폴더 고르기",
        ),
        ("button-of", "고르기"),
    ] {
        let node = format!("(row ({function} \"고르기\" 'choose-new-tab-folder look))");
        let drawn = drawn(&node, PLACE_AROUND, Appearance::Light);
        let [_, button, words] = <[Drawn; 3]>::try_from(drawn).unwrap();

        assert_eq!(words.text().text, "고르기", "{function}");
        assert_eq!(button.node.label.as_deref(), Some(label));
        let clicked = order("choose-new-tab-folder", None);
        assert_eq!(button.node.on_click, Some(clicked), "{function}");
    }
}

#[test]
fn words_that_do_not_fit_end_with_an_ellipsis_in_a_button_of_the_same_size() {
    let words = "다시 시작하기";

    let [button, _] = button(words, "new-tab");

    assert_eq!((button.area.width, button.area.height), (56.0, 28.0));
    let shipped = shipped_with_the_node(&node_of(words, "new-tab"), PLACE_AROUND);
    let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);
    assert!(document.ends_with_an_ellipsis(words));
}
