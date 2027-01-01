#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Data;

use crate::components::document::Document;
use crate::components::drawn::{Drawn, area, assert_near, color, drawn};

const PLACE_AROUND: (u16, u16) = (100, 40);
const POINTS_OF_THE_BOLD_WORDS: [(&str, f32); 10] = [
    ("볼 때 시작", 47.71),
    ("바로 시작", 44.62),
    ("100%", 35.0),
    ("90%", 28.85),
    ("80%", 28.92),
    ("네모", 20.76),
    ("막대", 20.76),
    ("밑줄", 20.76),
    ("Alt", 17.28),
    ("글자", 20.76),
];

fn track_of(name: &str, choices: [&str; 2]) -> String {
    let choices = choices.map(|choice| {
        format!("((choice-of-setting \"{name}\" (get sizes :size-choice) look) {choice})")
    });
    format!(
        "(row :align :start (on-the-track (list {}) look))",
        choices.join(" ")
    )
}

fn track_of_the_cursor(other: &str) -> String {
    track_of(
        "커서 모양",
        [
            "\"네모\" #t (list 'save-setting :cursor-shape :block)",
            &format!("\"{other}\" #f (list 'save-setting :cursor-shape :bar)"),
        ],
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
    let built = choices(&track_of_the_cursor("막대"));

    for ([choice, text], (words, background, under_the_pointer), label) in [
        (
            &built[0],
            ("네모", Some(0xff_ffff), 0xff_ffff),
            "커서 모양, 네모, 고름",
        ),
        (&built[1], ("막대", None, 0xcf_cfd8), "커서 모양, 막대"),
    ] {
        let style = &choice.node.style;
        assert_eq!(style.background, background.map(color), "{words}");
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(style.pressed_background, Some(color(0xff_ffff)));
        assert_eq!(choice.node.label.as_deref(), Some(label));
        let shown = text.text();
        assert_eq!(shown.text, words);
        assert_eq!(shown.is_bold, background.is_some(), "{words}");
    }
}

#[test]
fn each_choice_has_its_size_its_corners_and_its_words_in_the_middle() {
    for other in ["막대", "다시 시작하기"] {
        let built = choices(&track_of_the_cursor(other));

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
    let built = choices(&track_of(
        "Option 키",
        [
            "\"Alt\" #t (list 'save-setting :option-key :alt)",
            "\"글자\" #f (list 'save-setting :option-key :characters)",
        ],
    ));

    for ([choice, _], value) in built.iter().zip([":alt", ":characters"]) {
        let arguments = [":option-key", value].map(|word| Data::Symbol(word.to_owned()));
        let wanted = Order {
            command: "save-setting".to_owned(),
            arguments: arguments.to_vec(),
        };
        assert_eq!(choice.node.on_click, Some(wanted), "{value}");
    }
}

#[test]
fn the_words_that_the_settings_offer_fit_their_choices_also_when_they_are_bold() {
    let settings = Document::of("설정 화면/고를 수 있음");

    for (words, points) in POINTS_OF_THE_BOLD_WORDS {
        assert!(settings.width_of(words) >= points, "{words}");
    }
}
