#![cfg(test)]

use std::env;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStdout, Stdio};

use super::{
    ADD_A_DEVICE, IS_OPEN, OPEN_IT, SETTINGS, TYPE_A_CODE, makes_the_devices_of_the_person,
    opens_the_list,
};
use crate::keys_of_a_test::KeysOfATest;
use crate::relay_of_this_repository::{HOST, RelayOfThisRepository};
use crate::stage::{ENCLAVE, Stage};
use crate::window::Window;

const NAME_OF_THE_COMPUTER: &str = "HANJI_COMPUTER_OF_THE_TEST";
const COPY: &str = "복사";
const JOIN: &str = "참여";
const ADD: &str = "추가";
const ASKS_WHETHER_TO_JOIN: &str = "참여할까요?";
const WAITS_FOR_THE_JOINING: &str = "참여를 확인하면";
const JOINED: &str = "내 기기에 참여했어요";
const MAKES_ITS_KEYS_FOR_A_COMMAND: &str = "이 컴퓨터의 연결 설정 만들기. hanji 명령이 요청했어요";
const MAKES_THE_GROUP: &str = "내 기기 만들기: ";
const FOR_A_COMMAND: &str = "). hanji 명령이 요청했어요";
const TURNED_ON: &str = "다른 기기에서 열기를 켰어요";
const FINISHED: &str = "추가를 마쳤어요";

struct Computer {
    window: Window,
    keys: KeysOfATest,
    stage: Stage,
}

struct CommandOfAShell {
    program: Child,
    lines: BufReader<ChildStdout>,
}

impl CommandOfAShell {
    fn next_line(&mut self) -> String {
        let mut line = String::new();
        self.lines.read_line(&mut line).unwrap();
        line.trim_end().to_owned()
    }

    fn ends_well_after_saying(mut self) -> Vec<String> {
        let mut text = String::new();
        self.lines.read_to_string(&mut text).unwrap();
        let ended = self.program.wait_with_output().unwrap();
        let problems = String::from_utf8_lossy(&ended.stderr);
        assert!(ended.status.success(), "{text}{problems}");
        text.lines().map(str::to_owned).collect()
    }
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
            keys,
            stage,
        }
    }

    fn begins(&self, words: &[&str]) -> CommandOfAShell {
        let mut program = self
            .stage
            .app_in(&self.stage.programs)
            .arg("device")
            .args(words)
            .arg("--folder")
            .arg(&self.stage.folder)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let lines = BufReader::new(program.stdout.take().unwrap());
        CommandOfAShell { program, lines }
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
    home.window.presses_the_label(OPEN_IT);
    home.window.until_it_shows_the_label(IS_OPEN);
    home.window.presses_the_label(COPY);
    let group = home.window.until_it_writes_the_clipboard();
    relay.starts_again_and_lists(&group);
    home.window.until_no_label_has(COPY);

    home.window.presses_the_label(ADD_A_DEVICE);
    let code = home.window.until_it_shows_a_code();
    let mut work = Computer::of_the_person("work", 2);
    opens_the_list(&mut work.window);
    work.window.presses_the_label(TYPE_A_CODE);
    work.window.until_no_label_has(SETTINGS);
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

#[test]
#[ignore = "it needs a certificate for this computer that Windows trusts"]
fn commands_connect_two_computers_in_both_directions_with_one_question_for_each_act() {
    let mut relay = RelayOfThisRepository::that_lists_nobody();
    let mut home = Computer::of_the_person("home-by-commands", 1);
    home.says_where_it_is_typed("typed at");
    home.window
        .until_it_shows_the_line("typed at home-by-commands");
    let founds = home.begins(&["create-group"]);
    home.window
        .until_the_lines_of_a_notice_say(MAKES_ITS_KEYS_FOR_A_COMMAND);
    home.window.until_the_lines_of_a_notice_say(MAKES_THE_GROUP);
    home.window.until_the_lines_of_a_notice_say(FOR_A_COMMAND);
    let group = founds.ends_well_after_saying();
    let on = home.begins(&["access", "on"]).ends_well_after_saying();
    assert_eq!(on.last().unwrap(), TURNED_ON);
    opens_the_list(&mut home.window);
    home.window.until_it_shows_the_label(IS_OPEN);
    home.window.presses_the_label(COPY);
    assert_eq!(group, [home.window.until_it_writes_the_clipboard()]);
    relay.starts_again_and_lists(&group[0]);
    home.window.until_no_label_has(COPY);

    let asked = home.keys.count_of_the_questions();
    let mut add = home.begins(&["add"]);
    let code = add.next_line();
    let mut work = Computer::of_the_person("work-by-commands", 2);
    work.says_where_it_is_typed("typed at");
    work.window
        .until_it_shows_the_line("typed at work-by-commands");
    let joined = work.begins(&["join", &code]).ends_well_after_saying();
    let added = add.ends_well_after_saying();
    assert_eq!(added.last().unwrap(), FINISHED);
    assert_eq!(home.keys.count_of_the_questions(), asked + 1);
    let [.., told, opened] = joined.as_slice() else {
        panic!("{joined:?}");
    };
    assert!(told.starts_with(JOINED), "{joined:?}");
    assert_eq!(opened, TURNED_ON);

    let name = env::var("COMPUTERNAME").unwrap();
    let listed = work.begins(&["list"]).ends_well_after_saying();
    assert_eq!(listed[2], IS_OPEN);
    assert!(
        listed.last().unwrap().starts_with(&format!("- {name} (")),
        "{listed:?}"
    );
    opens_the_list(&mut work.window);
    work.window.presses_the_label(&name);
    work.window
        .until_it_shows_the_line("typed at home-by-commands");
    home.window.presses_the_label(&name);
    home.window
        .until_it_shows_the_line("typed at work-by-commands");
}
