#![cfg(test)]

use std::env;

use super::{
    ADD_A_DEVICE, IS_OPEN, OPEN_IT, SETTINGS, makes_the_devices_of_the_person, opens_the_list,
};
use crate::keys_of_a_test::KeysOfATest;
use crate::relay_of_this_repository::{HOST, RelayOfThisRepository};
use crate::stage::{ENCLAVE, Stage};
use crate::window::Window;

const NAME_OF_THE_COMPUTER: &str = "HANJI_COMPUTER_OF_THE_TEST";
const COPY: &str = "복사";
const TYPE_A_CODE: &str = "코드 입력";
const JOIN: &str = "참여";
const ADD: &str = "추가";
const ASKS_WHETHER_TO_JOIN: &str = "참여할까요?";
const WAITS_FOR_THE_JOINING: &str = "참여를 확인하면";
const JOINED: &str = "내 기기에 참여했어요";

struct Computer {
    window: Window,
    _keys: KeysOfATest,
    _stage: Stage,
}

impl Computer {
    fn of_the_person(name: &'static str, number: u8) -> Self {
        let mut stage = Stage::named(name);
        stage.runs_cmd_with_the_lines(&format!("set relay {HOST}"));
        stage.environment.push((NAME_OF_THE_COMPUTER, name.into()));
        let keys = KeysOfATest::in_place_of((&stage.programs.join(ENCLAVE), number));
        let mut window = stage.opens_a_window();
        window.until_it_shows_a_prompt();
        Self {
            window,
            _keys: keys,
            _stage: stage,
        }
    }

    fn says_where_it_is_typed(&mut self, before: &str) {
        self.window
            .types_the_line(&format!("echo {before} %{NAME_OF_THE_COMPUTER}%"));
    }
}

#[test]
#[ignore = "it needs a certificate for this computer that Windows trusts"]
fn a_code_connects_two_computers_and_a_terminal_of_the_one_is_used_at_the_other() {
    let mut relay = RelayOfThisRepository::that_lists_nobody();
    let mut home = Computer::of_the_person("home", 1);
    home.says_where_it_is_typed("typed at");
    home.window.until_it_shows_the_line("typed at home");
    opens_the_list(&mut home.window);
    makes_the_devices_of_the_person(&mut home.window);
    home.window.presses_the_label(COPY);
    let group = home.window.until_it_writes_the_clipboard();
    relay.starts_again_and_lists(&group);
    home.window.until_it_shows_no_label(COPY);
    home.window.presses_the_label(OPEN_IT);
    home.window.until_it_shows_the_label(IS_OPEN);

    home.window.presses_the_label(ADD_A_DEVICE);
    let code = home.window.until_it_shows_a_code();
    let mut work = Computer::of_the_person("work", 2);
    opens_the_list(&mut work.window);
    work.window.presses_the_label(TYPE_A_CODE);
    work.window.until_it_shows_no_label(SETTINGS);
    work.window.types(&code);
    work.window.presses_the_label(JOIN);
    home.window.presses_the_label(ADD);
    home.window
        .until_it_shows_a_label_with(WAITS_FOR_THE_JOINING);
    work.window
        .until_it_shows_a_label_with(ASKS_WHETHER_TO_JOIN);
    work.window.presses_the_label(JOIN);
    work.window.until_it_shows_a_label_with(JOINED);

    work.window
        .presses_the_label(&env::var("COMPUTERNAME").unwrap());
    work.window.until_it_shows_the_line("typed at home");
    work.says_where_it_is_typed("typed from work at");
    work.window
        .until_it_shows_the_line("typed from work at home");
    home.window
        .until_it_shows_the_line("typed from work at home");
}
