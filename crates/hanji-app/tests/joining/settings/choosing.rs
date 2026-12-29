#![cfg(test)]

use hanji_configuration::pipe::shape::Point;

use super::shown::{
    NAMES, choose_in, chosen_in, opened_with, press_the_key_of_the_settings, shown_in,
    text_of_the_file,
};
use crate::drawn::{labels, last_picture};
use crate::pressed_keys::{ESCAPE, named};
use crate::world::{CELL, World, tabs};

type WordsAndWritten = (&'static str, &'static str);

const EACH_VALUE_OF_EACH_ROW: [(&str, &str, &[WordsAndWritten]); 9] = [
    (
        "에이전트 시작",
        ":start-agents",
        &[("볼 때", ":when-shown"), ("바로", ":at-once")],
    ),
    (
        "시작할 때 최대화",
        ":start-maximised",
        &[("켬", "#t"), ("끔", "#f")],
    ),
    ("알림", ":notifications", &[("켬", "#t"), ("끔", "#f")]),
    (
        "굵은 글자 밝게",
        ":bright-bold",
        &[("켬", "#t"), ("끔", "#f")],
    ),
    (
        "배경의 진하기",
        ":opacity",
        &[("100%", "1"), ("90%", "0.9"), ("80%", "0.8")],
    ),
    (
        "커서 모양",
        ":cursor-shape",
        &[("네모", ":block"), ("막대", ":bar"), ("밑줄", ":underline")],
    ),
    (
        "커서 깜빡임",
        ":cursor-blink",
        &[("켬", "#t"), ("끔", "#f")],
    ),
    (
        "선택하면 복사",
        ":copy-on-select",
        &[("켬", "#t"), ("끔", "#f")],
    ),
    (
        "Option 키",
        ":option-key",
        &[("Alt", ":alt"), ("글자", ":characters")],
    ),
];

fn select_the_word(world: &mut World) {
    let area = world.area_of_the_terminal(0);
    let on_the_word = Point {
        x: area.x + CELL.width / 2.0,
        y: area.y + CELL.height / 2.0,
    };
    world.forget();
    world.click(2, (on_the_word, &[]));
}

#[test]
fn the_rows_stand_in_their_order_with_the_values_in_force() {
    let world = opened_with(tabs(1), &[]);
    let drawn = labels(last_picture(&world)).into_iter();
    let names: Vec<&str> = drawn
        .map(|(_, text)| text)
        .filter(|text| NAMES.contains(text))
        .collect();
    assert_eq!(names, NAMES);
    for (name, shown) in [
        ("새 탭의 폴더", vec!["~/", "고르기"]),
        ("글꼴", vec!["Menlo", "고르기"]),
        ("글자 크기", vec!["14", "작게", "크게"]),
    ] {
        assert_eq!(shown_in(&world, name), shown);
    }
    for (name, chosen) in [
        ("에이전트 시작", "볼 때"),
        ("시작할 때 최대화", "끔"),
        ("알림", "켬"),
        ("굵은 글자 밝게", "끔"),
        ("배경의 진하기", "100%"),
        ("커서 모양", "네모"),
        ("커서 깜빡임", "끔"),
        ("선택하면 복사", "켬"),
        ("Option 키", "Alt"),
    ] {
        assert_eq!(chosen_in(&world, name).as_deref(), Some(chosen), "{name}");
    }
}

#[test]
fn each_value_of_each_row_is_in_force_and_shown_after_its_choice() {
    let mut world = opened_with(tabs(1), &[]);
    for (name, option, values) in EACH_VALUE_OF_EACH_ROW {
        for (words, written) in values {
            choose_in(&mut world, name, words);
            assert_eq!(chosen_in(&world, name).as_deref(), Some(*words), "{name}");
            let kept = text_of_the_file(&world, "settings.scm");
            assert!(kept.contains(&format!("{option} {written}")), "{kept}");
        }
    }
}

#[test]
fn the_file_keeps_the_order_of_the_options_and_not_that_of_the_rows() {
    let mut world = opened_with(tabs(1), &[]);
    choose_in(&mut world, "알림", "끔");
    choose_in(&mut world, "시작할 때 최대화", "켬");

    let kept = text_of_the_file(&world, "settings.scm");
    let place = |line: &str| kept.find(line).unwrap();
    assert!(
        place(":start-maximised #t") < place(":notifications #f"),
        "{kept}"
    );
}

#[test]
fn a_selection_leaves_the_clipboard_as_it_was_after_the_choice_and_after_a_new_start() {
    let mut world = opened_with(tabs(1), &[]);
    choose_in(&mut world, "선택하면 복사", "끔");
    world.press_and_let_go(named(ESCAPE));
    world.show(10, &["word"]);
    select_the_word(&mut world);
    assert_eq!(world.copied(), [""; 0]);

    world.start_the_app_again();
    world.show(10, &["word"]);
    select_the_word(&mut world);
    assert_eq!(world.copied(), [""; 0]);
    press_the_key_of_the_settings(&mut world);
    choose_in(&mut world, "선택하면 복사", "켬");
    world.press_and_let_go(named(ESCAPE));
    select_the_word(&mut world);
    assert_eq!(world.copied(), ["word"]);
}
