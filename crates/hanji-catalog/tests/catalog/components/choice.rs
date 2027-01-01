#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Data;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, shipped_with_the_node,
};

const PLACE_AROUND: (u16, u16) = (100, 40);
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

fn frame_of(chosen: (&str, bool), other: &str) -> String {
    let choice = |(words, is_chosen): (&str, bool)| {
        let [chosen, value] =
            [is_chosen, words == "켬"].map(|holds| if holds { "#t" } else { "#f" });
        format!(
            "((choice-of-setting \"알림\" look)
              \"{words}\" {chosen} (list 'save-setting :notifications {value}))"
        )
    };
    format!(
        "(row :align :start (frame-of-choices (list {} {}) look))",
        choice(chosen),
        choice((other, false))
    )
}

fn choices(node: &str) -> [[Drawn; 2]; 2] {
    let drawn = drawn(node, PLACE_AROUND, Appearance::Light);
    let [_, _, first, words_of_the_first, second, words_of_the_second] =
        <[Drawn; 6]>::try_from(drawn).unwrap();
    [[first, words_of_the_first], [second, words_of_the_second]]
}

#[test]
fn the_chosen_value_differs_from_another_in_its_background_its_weight_and_its_label() {
    let built = choices(&frame_of(("켬", true), "끔"));

    for ([choice, text], (words, background, under_the_pointer), label) in [
        (
            &built[0],
            ("켬", Some(0xcf_cfd8), 0xcf_cfd8),
            "알림, 켬, 고름",
        ),
        (&built[1], ("끔", None, 0xde_dee4), "알림, 끔"),
    ] {
        let style = &choice.node.style;
        assert_eq!(style.background, background.map(color), "{words}");
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
        assert_eq!(choice.node.label.as_deref(), Some(label));
        let shown = text.text();
        assert_eq!(shown.text, words);
        assert_eq!(shown.is_bold, background.is_some(), "{words}");
    }
}

#[test]
fn each_choice_has_its_size_its_corners_and_its_words_in_the_middle() {
    for (chosen, other) in [("켬", "끔"), ("켬", "다시 시작하기")] {
        let built = choices(&frame_of((chosen, true), other));

        for ([choice, text], from_the_left) in built.iter().zip([2.0, 46.0]) {
            assert_eq!(choice.area, area((from_the_left, 2.0), (44.0, 24.0)));
            assert_near(choice.node.style.radius, 4.0);
            let shown = text.text();
            assert_eq!((shown.size, shown.align), (12.0, TextAlign::Center));
            assert_eq!(shown.color, Some(color(0x1d_1d1f)));
            let start = choice.area.x + 4.0;
            assert_eq!((text.area.x, text.area.width), (start, 36.0));
            assert_near(text.middle_of_the_height() - choice.area.y, 12.0);
        }
    }
}

#[test]
fn a_click_runs_the_command_with_its_arguments_also_on_the_chosen_value() {
    let built = choices(&frame_of(("켬", true), "끔"));

    for ([choice, _], value) in built.iter().zip([true, false]) {
        let wanted = Order {
            command: "save-setting".to_owned(),
            arguments: vec![
                Data::Symbol(":notifications".to_owned()),
                Data::Boolean(value),
            ],
        };
        assert_eq!(choice.node.on_click, Some(wanted), "{value}");
    }
}

#[test]
fn the_words_that_the_settings_offer_fit_also_when_they_are_bold() {
    for (words, points) in POINTS_OF_THE_BOLD_WORDS {
        for is_chosen in [true, false] {
            let node = frame_of((words, is_chosen), "다른 값");
            let shipped = shipped_with_the_node(&node, PLACE_AROUND);
            let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);

            assert!(document.width_of(words) >= points, "{words}");
        }
    }
}
