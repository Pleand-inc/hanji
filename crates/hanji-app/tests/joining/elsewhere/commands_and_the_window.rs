#![cfg(test)]

use hanji_trust::{Act, GroupKind, Narrowing, Widening};

use super::commands_that_add::code_shown_by;
use super::commands_that_join::joins_with;
use super::device::Device;
use super::pairing::{NewDevice, enters_a_code_from, results, shown_code};
use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::trusting::{
    OF_A_COLLEAGUE, founds_an_organization_with_a_colleague, is_open_to_others, number,
};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers, record_founded_by};

const SOMETHING_GOES_ON: &str = "hanji가 다른 요청을 처리하고 있어요. 끝난 뒤 다시 실행해 주세요";
const TAKEN_OVER: &str =
    "hanji 창에서 기기 추가나 코드 입력을 새로 시작해서 그만뒀어요. 끝난 뒤 다시 실행해 주세요";

fn still_takes(others: &mut WorldWithOthers, code: &hanji_channel::Code) {
    let mut new = NewDevice::enters_the_room(others, code);
    new.goes_on_until(others, |new, _| new.was_invited);
}

#[test]
fn a_second_command_ends_at_once_and_the_list_is_answered() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    let second: [&[&str]; 2] = [&["add"], &["access", "on"]];
    for words in second {
        let ended = run(&mut others, words);
        assert_eq!(ended, Ended::without_its_end(SOMETHING_GOES_ON));
    }
    assert_eq!(run(&mut others, &["list"]).status, Some(0));
    still_takes(&mut others, &code);
}

#[test]
fn a_pairing_or_an_act_of_the_window_goes_on_beside_a_command() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.open_the_list();
    let code = shown_code(&mut others);
    let ended = run(&mut others, &["add"]);
    assert_eq!(ended, Ended::without_its_end(SOMETHING_GOES_ON));
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |_, others| others.panel_shows(LAPTOP));
    others.press("취소");
    new.goes_on_until(&mut others, |new, _| new.ended.is_some());

    others.open_the_list();
    others.enclave.nobody_answers_yet();
    others.press("켜기");
    others.wait_until("a number for the act", |others| {
        others.trust.numbers_given == 1
    });
    let ended = run(&mut others, &["access", "off"]);
    assert_eq!(ended, Ended::without_its_end(SOMETHING_GOES_ON));
    others.enclave.the_person_answers();
    others.act_until_done();
    let own = others.trust.own.clone();
    let opens = own.widens(Widening::TurnOn, number(1));
    assert_eq!(others.trust.acts, [opens]);
}

#[test]
fn a_press_that_begins_no_pairing_leaves_the_command_alone() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    others.open_the_list();
    others.press("끄기");
    others.act_until_done();
    assert_eq!(*others.trust.last_act(), Act::Narrow(Narrowing::TurnOff));
    others.press("닫기");
    others.steps(5);
    still_takes(&mut others, &code);
}

#[test]
fn a_pairing_of_the_window_takes_the_place_of_that_of_a_command() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    let before = code_shown_by(&mut others, &add);
    others.open_the_list();
    let code = shown_code(&mut others);
    assert_ne!(code.shown().to_string(), before.shown().to_string());
    let ended = add.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{TAKEN_OVER}\n"));

    let mut others = WorldWithOthers::of(&[]);
    let (join, _) = joins_with(&mut others, (GroupKind::Personal, &[]));
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let mut other = enters_a_code_from(&mut others, (device, record));
    other.invites(&mut others);
    let ended = join.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{TAKEN_OVER}\n"));
}

fn shows_the_page_of(others: &mut WorldWithOthers, name: &str) -> Vec<String> {
    others.open_the_list();
    others.press_beside(name, "관리");
    others.steps(2);
    others.panel()
}

#[test]
fn no_command_changes_the_page_that_is_open() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let page = shows_the_page_of(&mut others, AT_WORK);
    let add = RunningCommand::begin(&others, &["add"]);
    let code = code_shown_by(&mut others, &add);
    let mut new = NewDevice::enters_the_room(&others, &code);
    new.goes_on_until(&mut others, |new, _| new.was_invited);
    new.joins(&others);
    new.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    assert_eq!(add.ends(&mut others).status, Some(0));
    assert_eq!(others.panel(), page);
    let access: [&[&str]; 2] = [&["access", "on"], &["access", "off"]];
    for words in access {
        assert_eq!(run(&mut others, words).status, Some(0));
        assert_eq!(others.panel(), page);
    }

    let mut others = WorldWithOthers::of(&[]);
    founds_an_organization_with_a_colleague(&mut others);
    let page = shows_the_page_of(&mut others, OF_A_COLLEAGUE);
    assert_eq!(run(&mut others, &["create-group"]).status, Some(0));
    assert_eq!(others.panel(), page);

    let mut others = WorldWithOthers::of(&[]);
    founds_an_organization_with_a_colleague(&mut others);
    let page = shows_the_page_of(&mut others, OF_A_COLLEAGUE);
    let (join, mut other) = joins_with(&mut others, (GroupKind::Personal, &[]));
    other.goes_on_until(&mut others, |other, _| other.has_joined);
    assert_eq!(join.ends(&mut others).status, Some(0));
    assert_eq!(others.panel(), page);
}

#[test]
fn each_key_reaches_the_terminal_while_a_command_runs() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let add = RunningCommand::begin(&others, &["add"]);
    others.world.type_text("l");
    let code = code_shown_by(&mut others, &add);
    others.world.type_text("s");
    still_takes(&mut others, &code);
    others.world.type_text("a");
    assert_eq!(others.world.holder.typed_into(10), b"lsa");
}
