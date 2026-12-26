#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Data;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, color, drawn, shipped_with_the_node,
};

const PLACE_AROUND: (u16, u16) = (60, 40);
const POINTS_OF_THE_BOLD_WORDS: [(&str, f32); 12] = [
    ("볼 때", 23.86),
    ("바로", 20.76),
    ("켬", 10.38),
    ("끔", 10.38),
    ("100%", 35.0),
    ("90%", 28.85),
    ("80%", 28.92),
    ("네모", 20.76),
    ("막대", 20.76),
    ("밑줄", 20.76),
    ("Alt", 17.28),
    ("글자", 20.76),
];

fn node_of(words: &str, is_chosen: bool) -> String {
    let [chosen, value] = [is_chosen, words == "켬"].map(|holds| if holds { "#t" } else { "#f" });
    format!(
        "(row :align :start
           ((choice-of-setting \"알림\" look)
            \"{words}\" {chosen} (list 'save-setting :notifications {value})))"
    )
}

fn choice(words: &str, is_chosen: bool) -> [Drawn; 2] {
    let node = node_of(words, is_chosen);
    let drawn = drawn(&node, PLACE_AROUND, Appearance::Light);
    let [_, choice, text] = <[Drawn; 3]>::try_from(drawn).unwrap();
    [choice, text]
}

#[test]
fn the_chosen_value_differs_from_another_in_its_background_its_weight_and_its_label() {
    for (words, is_chosen, (background, under_the_pointer), label) in [
        ("켬", true, (0xdc_dce2, 0xdc_dce2), "알림, 켬, 고름"),
        ("끔", false, (0xf3_f3f5, 0xe8_e8ec), "알림, 끔"),
    ] {
        let [choice, text] = choice(words, is_chosen);

        assert_eq!(choice.area, area((0.0, 0.0), (44.0, 24.0)));
        let style = &choice.node.style;
        assert_eq!(style.radius, 6.0);
        assert_eq!(style.background, Some(color(background)));
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(choice.node.label.as_deref(), Some(label));
        let shown = text.text();
        assert_eq!((shown.text.as_str(), shown.size), (words, 12.0));
        assert_eq!(shown.is_bold, is_chosen);
        assert_eq!(shown.color, Some(color(0x1d_1d1f)));
        assert_eq!((text.area.x, text.area.width), (4.0, 36.0));
    }
}

#[test]
fn a_click_runs_the_command_with_its_arguments_also_on_the_chosen_value() {
    for (words, is_chosen) in [("켬", true), ("끔", false)] {
        let [choice, _] = choice(words, is_chosen);

        let wanted = Order {
            command: "save-setting".to_owned(),
            arguments: vec![
                Data::Symbol(":notifications".to_owned()),
                Data::Boolean(words == "켬"),
            ],
        };
        assert_eq!(choice.node.on_click, Some(wanted), "{words}");
    }
}

#[test]
fn the_words_that_the_settings_offer_fit_also_when_they_are_bold() {
    for (words, points) in POINTS_OF_THE_BOLD_WORDS {
        for is_chosen in [true, false] {
            let shipped = shipped_with_the_node(&node_of(words, is_chosen), PLACE_AROUND);
            let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);

            assert!(document.width_of(words) >= points, "{words}");
        }
    }
}
