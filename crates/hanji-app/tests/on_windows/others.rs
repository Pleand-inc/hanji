#![cfg(test)]

mod two_computers;

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

use hanji_configuration::pipe::order::Act;

use crate::keys_of_a_test::KeysOfATest;
use crate::stage::{ENCLAVE, HANJI, HOLDER, Stage, program_that_was_built, wait_until};
use crate::starts_of_the_user::{
    another_start_at_the_sign_in, start_of_hanji_at_the_sign_in, take_the_start_of_hanji_away,
};
use crate::window::Window;

const COMPUTER_OF_GITHUB: &str = "GITHUB_ACTIONS";
const LINES: &str = "set relay relay.example.org";
const LIST: &str = "컴퓨터 선택";
const SETTINGS: &str = "이 컴퓨터의 연결 설정";
const MAKE_MY_DEVICES: &str = "내 기기 만들기";
const ADD_A_DEVICE: &str = "기기 추가";
const IS_CLOSED: &str = "다른 기기에서 열기가 꺼져 있어요";
const IS_OPEN: &str = "다른 기기에서 열기가 켜져 있어요";
const OPEN_IT: &str = "켜기";
const CLOSE_IT: &str = "끄기";
const TYPE_A_CODE: &str = "코드 입력";
const MAKING_ITS_KEYS: &str = "Windows의 확인 창에 답해 주세요. 이 컴퓨터의 연결 설정 만들기";
const MAKING_THE_GROUP: &str = "Windows의 확인 창에 답해 주세요. 내 기기 만들기: ";
const WHAT_WINDOWS_ASKS_FOR: &str = "Windows의 확인 창에 답해 주세요. 다른 기기에서 열기 켜기: ";
const FILE_FOR_THE_RELAY: &str = r"%APPDATA%\hanji\hanjirc에";
const NO_CHIP: &str = "보안 칩(TPM)";
const ACTS_AROUND_A_QUESTION: [Act; 2] = [
    Act::BringQuestionsToTheFront,
    Act::LeaveQuestionsWhereTheyAre,
];

struct StartOfHanji;

impl StartOfHanji {
    fn that_is_not_there() -> Self {
        assert!(
            env::var_os(COMPUTER_OF_GITHUB).is_some(),
            "this test changes what starts at the sign-in, so it runs on a computer of GitHub alone"
        );
        take_the_start_of_hanji_away();
        Self
    }
}

impl Drop for StartOfHanji {
    fn drop(&mut self) {
        take_the_start_of_hanji_away();
    }
}

fn stage_of_the_person(name: &str) -> Stage {
    let mut stage = Stage::named(name);
    stage.folder = stage.room.at("local").join("hanji");
    stage.runs_cmd_with_the_lines(LINES);
    fs::copy(program_that_was_built(HANJI), stage.programs.join(HANJI)).unwrap();
    stage
}

fn opens_the_list(window: &mut Window) {
    window.chooses_in_the_menus(LIST);
    window.until_it_shows_the_label(SETTINGS);
}

fn window_with_the_list(stage: &Stage) -> Window {
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
    opens_the_list(&mut window);
    window
}

fn makes_the_devices_of_the_person(window: &mut Window) {
    window.presses_the_label(MAKE_MY_DEVICES);
    window.until_it_shows_a_label_with(MAKING_ITS_KEYS);
    window.until_it_shows_a_label_with(MAKING_THE_GROUP);
    window.until_it_shows_the_label(ADD_A_DEVICE);
    window.until_it_shows_the_label(IS_CLOSED);
}

fn starts_the_holder(stage: &Stage) {
    let status = Command::new(stage.programs.join(HANJI))
        .arg("--start-the-holder")
        .envs(stage.environment.iter().cloned())
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
    wait_until("the pipe of the holder", || {
        stage.file_of_the_pipe().exists()
    });
}

fn has_the_program(stage: &Stage, name: &str) -> bool {
    stage.program_of_the_holder() == fs::canonicalize(stage.programs.join(name)).unwrap()
}

#[test]
fn the_start_at_the_sign_in_starts_the_holder_of_the_person_once_and_opens_no_window() {
    let stage = stage_of_the_person("at-the-sign-in");
    starts_the_holder(&stage);
    assert!(has_the_program(&stage, HOLDER));
    let holder = stage.holder();
    starts_the_holder(&stage);
    assert_eq!(stage.holder(), holder);
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
    assert_eq!(stage.holder(), holder);
}

#[test]
#[ignore = "it changes what starts at the sign-in of the user"]
fn a_computer_that_is_open_to_other_devices_starts_its_holder_at_the_sign_in() {
    let _start = StartOfHanji::that_is_not_there();
    let stage = stage_of_the_person("open-to-others");
    let keys = KeysOfATest::in_place_of((&stage.programs.join(ENCLAVE), 1));
    let mut window = window_with_the_list(&stage);
    makes_the_devices_of_the_person(&mut window);
    assert_eq!(start_of_hanji_at_the_sign_in(), "");
    let asked = keys.count_of_the_questions();
    window.acts.clear();
    window.presses_the_label(OPEN_IT);
    window.until_it_shows_a_label_with(WHAT_WINDOWS_ASKS_FOR);
    window.until_it_shows_the_label(IS_OPEN);
    window.until_no_label_has(WHAT_WINDOWS_ASKS_FOR);
    assert_eq!(keys.count_of_the_questions(), asked + 1);
    assert_eq!(window.acts, ACTS_AROUND_A_QUESTION);
    let program = stage.programs.join(HANJI);
    let command = format!("\"{}\" \"--start-the-holder\"", program.display());
    wait_until("the start at the sign-in", || {
        start_of_hanji_at_the_sign_in() == command
    });
    window.presses_the_label(CLOSE_IT);
    window.until_it_shows_the_label(IS_CLOSED);
    assert_eq!(window.acts, ACTS_AROUND_A_QUESTION);
    wait_until("the end of the start at the sign-in", || {
        start_of_hanji_at_the_sign_in().is_empty()
    });
}

#[test]
#[ignore = "it changes what starts at the sign-in of the user"]
fn a_holder_of_a_named_folder_leaves_the_start_at_the_sign_in_as_it_is() {
    let _start = StartOfHanji::that_is_not_there();
    another_start_at_the_sign_in("another");
    let mut stage = stage_of_the_person("of-a-named-folder");
    stage.folder = stage.room.at("held");
    let _keys = KeysOfATest::in_place_of((&stage.programs.join(ENCLAVE), 1));
    let mut window = window_with_the_list(&stage);
    makes_the_devices_of_the_person(&mut window);
    window.presses_the_label(OPEN_IT);
    window.until_it_shows_the_label(IS_OPEN);
    assert_eq!(start_of_hanji_at_the_sign_in(), "another");
    window.presses_the_label(CLOSE_IT);
    window.until_it_shows_the_label(IS_CLOSED);
    assert_eq!(start_of_hanji_at_the_sign_in(), "another");
}

#[test]
fn a_window_without_a_relay_names_the_file_for_it() {
    let stage = stage_of_the_person("without-a-relay");
    stage.runs_cmd_with_the_lines("");
    let mut window = window_with_the_list(&stage);
    window.presses_the_label(TYPE_A_CODE);
    window.until_it_shows_a_label_with(FILE_FOR_THE_RELAY);
}

#[test]
#[ignore = "the program of the keys asks the person at a computer with Windows Hello"]
fn a_computer_without_windows_hello_says_that_it_has_no_chip_for_the_keys() {
    let stage = stage_of_the_person("without-a-chip");
    assert!(Path::new(&stage.programs.join(ENCLAVE)).is_file());
    let mut window = window_with_the_list(&stage);
    window.presses_the_label(MAKE_MY_DEVICES);
    window.until_it_shows_a_label_with(NO_CHIP);
}
