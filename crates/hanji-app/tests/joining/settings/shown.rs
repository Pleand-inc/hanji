#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use hanji_protocol::tabs::Tab;

use crate::as_shipped::click_the_button;
use crate::drawn::{labels, last_picture};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::World;

pub const NAMES: [&str; 14] = [
    "시작 폴더",
    "꺼진 탭",
    "최대화해서 열기",
    "알림",
    "글꼴",
    "글자 크기",
    "배경의 진하기",
    "커서 모양",
    "커서 깜빡임",
    "굵은 글자 밝게",
    "선택하면 복사",
    "Option 키",
    "Claude에게 맡기기",
    "설정 파일",
];
pub const HEIGHT_WITH_ROOM_FOR_EVERY_ROW: f32 = 1_200.0;
const TITLES: [&str; 4] = ["시작", "모양", "입력", "직접 만들기"];
pub const READS_AGAIN: &str = "
(define-command 'read-again (lambda () (reload-configuration)))
(bind-key \"cmd+u\" 'read-again)";
const ROW_THAT_EVERY_SETTINGS_HOLD: &str = "설정 파일, init.scm";
const MILLISECONDS_OF_A_NOTICE: u64 = 6_000;
const THE_CHOSEN_ONE: &str = ", 고름";

pub fn write_a_file(world: &World, (name, text): (&str, &str)) {
    let path = path_of_the_file(world, name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

pub fn path_of_the_file(world: &World, name: &str) -> PathBuf {
    world.folder.join(".config/hanji").join(name)
}

pub fn text_of_the_file(world: &World, name: &str) -> String {
    fs::read_to_string(path_of_the_file(world, name)).unwrap()
}

pub fn started_as_shipped(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    let mut world = World::unattached_as_shipped(HolderOfATest::with(tabs));
    world.window.size.height = HEIGHT_WITH_ROOM_FOR_EVERY_ROW;
    for file in files {
        write_a_file(&world, *file);
    }
    world.begin_the_holder();
    world.start_the_app_again();
    world.wait(MILLISECONDS_OF_A_NOTICE);
    world
}

pub fn started_with(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    let mut world = started_as_shipped(tabs, files);
    world.forget();
    world
}

pub fn press_the_key_of_the_settings(world: &mut World) {
    world.press_and_let_go(command(","));
}

pub fn opened_with(tabs: Vec<Tab>, files: &[(&str, &str)]) -> World {
    let mut world = started_with(tabs, files);
    press_the_key_of_the_settings(&mut world);
    assert!(are_open(&world));
    world
}

pub fn are_open(world: &World) -> bool {
    world.labels().contains(&ROW_THAT_EVERY_SETTINGS_HOLD)
}

pub fn shown_in(world: &World, name: &str) -> Vec<String> {
    let drawn = labels(last_picture(world)).into_iter();
    drawn
        .map(|(_, text)| text)
        .filter(|text| !text.is_empty())
        .skip_while(|text| *text != name)
        .skip(1)
        .take_while(|text| !NAMES.contains(text) && !TITLES.contains(text))
        .map(str::to_owned)
        .collect()
}

fn before_the_turn_to(words: &str) -> Option<&'static str> {
    match words {
        "켬" => Some("끔"),
        "끔" => Some("켬"),
        _ => None,
    }
}

pub fn chosen_in(world: &World, name: &str) -> Option<String> {
    world.labels().into_iter().find_map(|label| {
        let words = label.strip_prefix(name)?.strip_prefix(", ")?;
        let of_a_switch = before_the_turn_to(words).map(|_| words);
        let chosen = words.strip_suffix(THE_CHOSEN_ONE).or(of_a_switch);
        chosen.map(str::to_owned)
    })
}

pub fn choose_in(world: &mut World, name: &str, words: &str) {
    let is_chosen = chosen_in(world, name).as_deref() == Some(words);
    let ending = if is_chosen { THE_CHOSEN_ONE } else { "" };
    let of_the_choice = format!("{words}{ending}");
    let told = before_the_turn_to(words).unwrap_or(&of_the_choice);
    click_the_button(world, &format!("{name}, {told}"));
}

pub fn open_in(world: &mut World, name: &str) {
    let start = format!("{name}, ");
    let labels = world.labels().into_iter();
    let rows: Vec<String> = labels
        .filter(|label| label.starts_with(&start))
        .map(str::to_owned)
        .collect();
    let [row] = rows.as_slice() else {
        panic!("{name}: {rows:?}");
    };
    click_the_button(world, row);
}

pub fn press_in(world: &mut World, name: &str, words: &str) {
    click_the_button(world, &format!("{name} {words}"));
}
