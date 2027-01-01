#![cfg(test)]

use super::palette::{
    COUNT_OF_THE_DEFAULT_COMMANDS, NEW_TAB, area_of_the_row, every_command, opened_over,
    opened_with_the_init, rows, text_of_the_field, write,
};
use crate::drawn::{labels, last_picture};
use crate::first_start::shown::reads_the_files_again;
use crate::settings::shown::write_a_file;
use crate::world::{World, tabs};

const OF_THE_DEFAULT: [&str; COUNT_OF_THE_DEFAULT_COMMANDS] = [
    "새 탭",
    "다른 폴더에서 새 탭…",
    "이전 탭",
    "다음 탭",
    "확인할 다음 탭",
    "탭을 위로",
    "탭을 아래로",
    "탭 이름 바꾸기",
    "서랍 열고 닫기",
    "에이전트와 서랍 오가기",
    "탭이나 서랍 닫기",
    "빠른 터미널",
    "새 탭의 폴더 고르기…",
    "글꼴 고르기…",
    "글자 작게",
    "글자 크게",
    "설정",
    "설정 파일 열기",
    "Claude에게 설정 맡기기",
];
const REVIEW: &str = "
(define-command 'review :title \"리뷰 탭 열기\" (lambda () (open-tab)))
(define-command 'tidy (lambda () #t))";

fn commands_with(init: &str) -> Vec<String> {
    every_command(&mut opened_with_the_init(tabs(1), init))
}

fn first_with(init: &str) -> String {
    commands_with(init).swap_remove(0)
}

fn key_beside(world: &World, title: &str) -> String {
    let row = area_of_the_row(world, title);
    let drawn = labels(last_picture(world)).into_iter();
    let in_the_row = drawn.filter(|(area, _)| {
        area.x >= row.x
            && area.x + area.width <= row.x + row.width
            && area.y >= row.y
            && area.y + area.height <= row.y + row.height
    });
    let texts: Vec<&str> = in_the_row.map(|(_, text)| text).collect();
    let [held, key] = texts[..] else {
        panic!("{title}: {texts:?}");
    };
    assert_eq!(held, title);
    key.to_owned()
}

#[test]
fn without_a_configuration_the_list_holds_the_commands_with_a_title_in_their_order() {
    assert_eq!(every_command(&mut opened_over(tabs(1))), OF_THE_DEFAULT);
}

#[test]
fn the_commands_of_the_person_stand_after_those_of_the_default_configuration() {
    let commands = commands_with(REVIEW);

    let (of_the_default, own) = commands.split_at(COUNT_OF_THE_DEFAULT_COMMANDS);
    assert_eq!(of_the_default, OF_THE_DEFAULT);
    assert_eq!(own, ["리뷰 탭 열기", "tidy"]);
}

#[test]
fn a_command_that_needs_a_value_is_not_in_the_list() {
    let commands = commands_with(
        "(define-command 'needs-one :title \"하나가 필요해요\" (lambda (one) one))
         (define-command 'takes-any (lambda any any))",
    );

    assert_eq!(commands[COUNT_OF_THE_DEFAULT_COMMANDS..], ["takes-any"]);
}

#[test]
fn a_default_command_that_the_person_defined_anew_keeps_its_place_and_its_title() {
    let anew = first_with("(define-command 'new-tab (lambda () #t))");
    let with_a_title = first_with("(define-command 'new-tab :title \"작업 탭\" (lambda () #t))");
    let with_a_value = commands_with(
        "(define-command 'move-keyboard (lambda (place) place))
         (bind-key \"cmd+shift+j\" 'toggle-drawer)",
    );

    assert_eq!([anew, with_a_title], ["새 탭", "작업 탭"]);
    let without_it = OF_THE_DEFAULT.into_iter();
    let without_it = without_it.filter(|title| *title != "에이전트와 서랍 오가기");
    assert_eq!(with_a_value, without_it.collect::<Vec<_>>());
}

#[test]
fn a_default_command_without_a_title_is_listed_only_when_the_person_gives_it_one() {
    let without = commands_with("(define-command 'close-settings (lambda () (close-settings)))");
    let with_one = commands_with(
        "(define-command 'close-settings :title \"설정 닫기\" (lambda () (close-settings)))",
    );

    assert_eq!(without, OF_THE_DEFAULT);
    let place = with_one.iter().position(|title| title == "설정 닫기");
    let place = place.unwrap();
    assert_eq!(with_one[place - 1], "설정");
    assert_eq!(with_one[place + 1], "설정 파일 열기");
}

#[test]
fn a_command_of_a_saved_file_comes_into_the_open_list_and_the_text_stays() {
    let mut world = opened_over(tabs(1));
    write(&mut world, "리뷰");
    assert_eq!(rows(&world), [""; 0]);

    write_a_file(&world, ("init.scm", REVIEW));
    reads_the_files_again(&mut world);

    assert_eq!(rows(&world), ["리뷰 탭 열기"]);
    assert_eq!(text_of_the_field(&world), "리뷰");
}

#[test]
fn a_row_shows_the_key_that_runs_its_command_without_a_value() {
    let greet = "(define-command 'greet (lambda any any)) (bind-key \"cmd+e\" 'greet \"a\")";
    for (text, title, key) in [
        ("", NEW_TAB, "⌘T"),
        ("설정", "설정", "⌘,"),
        ("글자", "글자 크게", ""),
        ("greet", "greet", ""),
    ] {
        let mut world = opened_with_the_init(tabs(1), greet);

        write(&mut world, text);

        assert_eq!(key_beside(&world, title), key, "{title}");
    }
}
