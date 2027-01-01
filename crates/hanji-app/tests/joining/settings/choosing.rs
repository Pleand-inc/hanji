#![cfg(test)]

use hanji_configuration::pipe::shape::Point;

use super::shown::{
    choose_in, chosen_in, opened_with, press_the_key_of_the_settings, text_of_the_file,
};
use crate::drawn::{labels, last_picture};
use crate::pressed_keys::{ESCAPE, named};
use crate::world::{CELL, World, tabs};

type WordsAndWritten = (&'static str, &'static str);

const SIGN_THAT_CLOSES: &str = "✕";
const WORDS_OF_THE_GROUPS: [&[&str]; 4] = [
    &[
        "시작",
        "시작 폴더",
        "새 탭이 여기에서 열려요",
        "~/",
        "›",
        "꺼진 탭",
        "hanji를 다시 켰을 때",
        "볼 때 시작",
        "바로 시작",
        "최대화해서 열기",
        "알림",
    ],
    &[
        "모양",
        "글꼴",
        "Menlo",
        "›",
        "글자 크기",
        "−",
        "14",
        "+",
        "배경의 진하기",
        "100%",
        "90%",
        "80%",
        "커서 모양",
        "네모",
        "막대",
        "밑줄",
        "커서 깜빡임",
        "굵은 글자 밝게",
    ],
    &["입력", "선택하면 복사", "Option 키", "Alt", "글자"],
    &[
        "직접 만들기",
        "Claude에게 맡기기",
        "화면, 명령, 단축키를 말로 바꿔요",
        "새 탭에서 열기",
        "›",
        "설정 파일",
        "Lisp로 직접 바꿔요. 저장하면 바로 적용돼요",
        "init.scm",
        "›",
    ],
];

const EACH_VALUE_OF_EACH_ROW: [(&str, &str, &[WordsAndWritten]); 9] = [
    (
        "꺼진 탭",
        ":start-agents",
        &[("볼 때 시작", ":when-shown"), ("바로 시작", ":at-once")],
    ),
    (
        "최대화해서 열기",
        ":start-maximised",
        &[("켬", "#t"), ("끔", "#f")],
    ),
    ("알림", ":notifications", &[("끔", "#f"), ("켬", "#t")]),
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
        &[("끔", "#f"), ("켬", "#t")],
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
fn the_groups_hold_their_rows_with_the_values_in_force_and_no_other_word() {
    let world = opened_with(tabs(1), &[]);
    let drawn = labels(last_picture(&world)).into_iter();
    let words: Vec<&str> = drawn
        .map(|(_, text)| text)
        .filter(|text| !text.is_empty())
        .skip_while(|text| *text != SIGN_THAT_CLOSES)
        .skip(1)
        .collect();
    assert_eq!(words, WORDS_OF_THE_GROUPS.concat());
    for (name, chosen) in [
        ("꺼진 탭", "볼 때 시작"),
        ("최대화해서 열기", "끔"),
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
    choose_in(&mut world, "커서 깜빡임", "켬");
    choose_in(&mut world, "굵은 글자 밝게", "켬");

    let kept = text_of_the_file(&world, "settings.scm");
    let place = |line: &str| kept.find(line).unwrap();
    assert!(
        place(":bright-bold #t") < place(":cursor-blink #t"),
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
