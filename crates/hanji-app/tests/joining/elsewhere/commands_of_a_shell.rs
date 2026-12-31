#![cfg(test)]

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::Duration;

use hanji_app::others::door::place_for_commands_in;
use hanji_channel::Code;
use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};

use super::commands_that_add::code_shown_by;
use super::presses_without_a_relay::{HOLDER_IS_OLDER, NO_RELAY};
use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::told_relays::{NAMES_THE_RELAY, holder_of_the_version_before};
use super::trusting::is_open_to_others;
use super::world_with_others::{AT_WORK, WorldWithOthers};

const EVERY_COMMAND: [&[&str]; 7] = [
    &["list"],
    &["group", "add"],
    &["add"],
    &["join", "482173019426"],
    &["access", "on"],
    &["access", "off"],
    &["reset"],
];
const NOT_OPEN: &str = "hanji가 이 컴퓨터에서 열려 있지 않아요. hanji를 연 뒤 다시 실행해 주세요";
const ENDED_BEFORE: &str =
    "hanji가 종료돼서 끝까지 하지 못했어요. hanji를 연 뒤 hanji device list로 확인해 주세요";
const TRUST_IS_NOT_KNOWN: &str =
    "이 컴퓨터의 터미널과 연결되지 않아서 실행하지 못했어요. 잠시 뒤에 다시 실행해 주세요";
const NOT_SAVED: &str =
    "저장하지 못해서 적용하지 못했어요. 디스크 공간을 확인하고 다시 시도해 주세요";
const NOT_ANSWERED: &str = "적용됐는지 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요";
const LONGER_THAN_AN_ANSWER_TAKES: Duration = Duration::from_secs(11);
const LONGER_THAN_THE_APP_RESTS_BETWEEN_TWO_TRIES: Duration = Duration::from_secs(2);
const LONGER_THAN_A_VISITOR_STAYS_SILENT: Duration = Duration::from_secs(6);
const MORE_THAN_A_COMMAND: usize = 300;
const MODE_OF_A_SOCKET_OF_ITS_USER: u32 = 0o600;

fn connects(others: &WorldWithOthers) -> UnixStream {
    let place = place_for_commands_in(&others.world.folder.join("h"));
    let stream = UnixStream::connect(place).unwrap();
    stream.set_nonblocking(true).unwrap();
    stream
}

fn is_closed_without_a_byte(stream: &mut UnixStream) -> bool {
    match stream.read(&mut [0; 16]) {
        Ok(count) => {
            assert_eq!(count, 0);
            true
        }
        Err(cause) => cause.kind() != ErrorKind::WouldBlock,
    }
}

#[test]
fn a_command_is_answered_by_the_app_that_is_open_also_after_it_was_opened_again() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let before = run(&mut others, &["list"]);
    assert_eq!((before.status, before.problems.as_str()), (Some(0), ""));
    others.start_the_app_again();
    assert_eq!(run(&mut others, &["list"]), before);
}

#[test]
fn an_app_takes_a_command_from_its_first_tab_on_and_answers_when_it_was_told_of_the_trust() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.start_the_app_again_while_nobody_tells_it_of_the_trust();
    assert_eq!(others.world.shown_tab(), Some(1));

    let mut list = RunningCommand::begin(&others, &["list"]);
    others.steps(200);
    assert!(!list.is_ended());

    others.trust.begin();
    others.time_passes(LONGER_THAN_THE_APP_RESTS_BETWEEN_TWO_TRIES);
    assert_eq!(list.ends(&mut others).status, Some(0));
}

#[test]
fn without_an_open_app_each_command_says_so_also_where_an_app_left_its_place() {
    let others = WorldWithOthers::of(&[]);
    let folder = others.world.folder.join("without-an-app");
    fs::create_dir(&folder).unwrap();
    for words in EVERY_COMMAND {
        let ended = RunningCommand::in_the_folder(&folder, words).ends_alone();
        assert_eq!(ended, Ended::without_its_end(NOT_OPEN), "{words:?}");
    }
    drop(UnixListener::bind(place_for_commands_in(&folder)).unwrap());
    let ended = RunningCommand::in_the_folder(&folder, &["list"]).ends_alone();
    assert_eq!(ended, Ended::without_its_end(NOT_OPEN));
}

#[test]
fn a_command_that_is_called_wrongly_prints_the_commands_and_changes_nothing() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let every_wrong_call: [&[&str]; 9] = [
        &[],
        &["ad"],
        &["join"],
        &["join", "1234"],
        &["join", "--open", "482173019426"],
        &["access"],
        &["access", "maybe"],
        &["list", "all"],
        &["reset", "--closed"],
    ];
    for words in every_wrong_call {
        let ended = run(&mut others, words);
        assert_eq!(ended.status, Some(2), "{words:?}");
        assert_eq!(ended.lines, [""; 0]);
        for usage in ["hanji device add\n", "hanji device access on|off\n"] {
            assert!(ended.problems.contains(usage), "{}", ended.problems);
        }
    }
    assert_eq!(others.trust.acts, []);
    assert_eq!(others.trust.heard, []);
}

#[test]
fn the_place_of_the_commands_is_a_socket_of_its_user_alone() {
    let others = WorldWithOthers::of(&[]);
    let place = place_for_commands_in(&others.world.folder.join("h"));
    let mode = fs::metadata(place).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, MODE_OF_A_SOCKET_OF_ITS_USER);
}

#[test]
fn a_program_that_sends_no_command_is_let_go_and_the_next_command_is_answered() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let too_long = vec![0; MORE_THAN_A_COMMAND];
    for sent in [b"\x00\x00\x00\x02hi".as_slice(), &too_long] {
        let mut stream = connects(&others);
        stream.write_all(sent).unwrap();
        others.steps(5);
        assert!(is_closed_without_a_byte(&mut stream));
    }
    let mut silent = connects(&others);
    others.steps(5);
    assert!(!is_closed_without_a_byte(&mut silent));
    others.time_passes(LONGER_THAN_A_VISITOR_STAYS_SILENT);
    assert!(is_closed_without_a_byte(&mut silent));
    assert_eq!(run(&mut others, &["list"]).status, Some(0));
    assert_eq!(others.trust.acts, []);
}

#[test]
fn a_command_whose_app_ends_before_it_says_so() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    code_shown_by(&mut others, &add);
    others.start_the_app_again();
    let ended = add.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{ENDED_BEFORE}\n"));
}

#[test]
fn a_command_waits_ten_seconds_for_what_the_holder_tells() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.trust.end();
    others.steps(3);
    let mut list = RunningCommand::begin(&others, &["list"]);
    others.steps(200);
    assert!(!list.is_ended());
    others.time_passes(LONGER_THAN_AN_ANSWER_TAKES);
    let ended = list.ends(&mut others);
    assert_eq!(ended, Ended::without_its_end(TRUST_IS_NOT_KNOWN));

    let list = RunningCommand::begin(&others, &["list"]);
    others.steps(200);
    others.trust.begin();
    assert_eq!(list.ends(&mut others).status, Some(0));
}

#[test]
fn an_act_that_the_holder_refuses_or_does_not_answer_ends_the_command_with_the_text_of_the_window()
{
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.trust.answers_with = Some(AnswerToAnAct::Refused(ActRefusal::NotSaved));
    let ended = run(&mut others, &["access", "off"]);
    assert_eq!(ended, Ended::without_its_end(NOT_SAVED));

    others.trust.answers_with = None;
    let off = RunningCommand::begin(&others, &["access", "off"]);
    others.act_until_done();
    others.time_passes(LONGER_THAN_AN_ANSWER_TAKES);
    assert_eq!(off.ends(&mut others), Ended::without_its_end(NOT_ANSWERED));
}

fn assert_that_each_command_over_the_relay_says(text: &str, others: &mut WorldWithOthers) {
    let code = Code::draw(412).unwrap().shown();
    let over_the_relay: [&[&str]; 3] = [&["add"], &["join", &code], &["access", "on"]];
    for words in over_the_relay {
        let ended = run(others, words);
        assert_eq!(ended, Ended::without_its_end(text), "{words:?}");
    }
    assert_eq!(others.enclave.questions(), [""; 0]);
    assert_eq!(others.relay.count_of_the_guests, 0);
}

#[test]
fn without_a_relay_each_command_that_needs_one_says_how_to_name_it() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    assert_that_each_command_over_the_relay_says(NO_RELAY, &mut others);
}

#[test]
fn beside_a_holder_that_knows_no_relay_each_command_that_needs_one_says_so() {
    let mut others = WorldWithOthers::beside(holder_of_the_version_before(), &[AT_WORK]);
    others.world.put_the_program("hanji-holder");
    others.write_the_lines_of_the_user(NAMES_THE_RELAY);
    others.start_the_app_again();
    assert_that_each_command_over_the_relay_says(HOLDER_IS_OLDER, &mut others);
}
