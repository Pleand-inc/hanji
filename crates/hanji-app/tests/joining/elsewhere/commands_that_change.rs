#![cfg(test)]

use hanji_protocol::trust::{AnswerToSettingUp, FromApp, OwnKeys, SetUp, ToApp};
use hanji_trust::{Act, Body, GroupId, Narrowing, Record, Widening};

use super::commands_that_add::adds_a_device_that_was_invited;
use super::device::Device;
use super::pairing::results;
use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::trusting::{
    IS_OFF, IS_ON, OF_A_COLLEAGUE, founds_an_organization_with_a_colleague, is_open_to_others,
    last_body, number,
};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};
use crate::world::NAME_OF_THIS_COMPUTER;

const FOUNDED_ALREADY: &str =
    "이 컴퓨터는 이미 내 기기에 있어요. 새로 만들려면 먼저 hanji device reset을 실행해 주세요";
const NO_SECURE_ENCLAVE: &str =
    "이 컴퓨터에는 Secure Enclave가 없어서 다른 기기와 연결할 수 없어요";
const TURNED_ON: &str = "다른 기기에서 열기를 켰어요";
const TURNED_OFF: &str = "다른 기기에서 열기를 껐어요";
const ANSWER_HERE: &str = "이 컴퓨터의 화면에서 확인해 주세요";
const CLOSED_WITHOUT_A_GROUP: &str = "이 컴퓨터가 그룹에 없어서 다른 기기에서 열기를 켜지 않았어요. 먼저 hanji device create-group으로 내 기기를 만들거나 hanji device join으로 참여해 주세요";
const IN_NO_GROUP: &str = "이 컴퓨터는 그룹에 없어요. hanji device create-group으로 내 기기를 만들거나 hanji device join으로 참여할 수 있어요";
const NOT_JOINED: &str =
    "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요";
const NEEDS_THE_OPTION: &str = "연결 설정을 새로 하면 이 컴퓨터가 내 기기, 플랜드에서 빠져요. 계속하려면 hanji device reset --lose-groups를 실행해 주세요";
const LEAVES_ITS_GROUPS: &str = "연결 설정을 새로 해서 내 기기, 플랜드에서 빠져요";
const SET_UP_ANEW: &str = "연결 설정을 새로 만들었어요";

fn identity_of(group: GroupId) -> String {
    let digits: Vec<String> = group
        .bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    digits.concat()
}

fn has_no_keys(others: &mut WorldWithOthers) -> OwnKeys {
    let made = std::mem::take(&mut others.trust.keys);
    others.trust.tell_everything();
    others.steps(2);
    made
}

fn digits_of_this_computer(others: &WorldWithOthers) -> String {
    let digits = others.trust.own.card.keys().digits();
    format!("이 컴퓨터의 숫자: {digits}")
}

#[test]
fn a_group_is_founded_with_one_question_and_its_identity_is_printed() {
    for has_keys in [true, false] {
        let mut others = WorldWithOthers::of(&[]);
        let made = (!has_keys).then(|| has_no_keys(&mut others));
        let founds = RunningCommand::begin(&others, &["create-group"]);
        if let Some(made) = made {
            others.wait_until("the wish for keys", |others| !others.trust.heard.is_empty());
            others
                .trust
                .tell(&ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
            others.trust.keys = made;
            others.trust.tell_everything();
        }
        others.act_until_done();
        assert!(matches!(last_body(&others), Body::Found(_)));
        let group = others.trust.personal.as_ref().map(Record::group).unwrap();
        let ended = founds.ends(&mut others);
        assert_eq!(ended, Ended::after_saying(&[&identity_of(group)]));
        let digits = others.trust.own.card.keys().digits();
        let question =
            format!("내 기기 만들기: {NAME_OF_THIS_COMPUTER} ({digits}). hanji 명령이 요청했어요");
        assert_eq!(others.enclave.questions(), [question]);
    }
}

#[test]
fn no_second_group_is_founded() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let ended = run(&mut others, &["create-group"]);
    assert_eq!(ended, Ended::without_its_end(FOUNDED_ALREADY));
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn a_computer_that_can_have_no_keys_says_so() {
    let mut others = WorldWithOthers::of(&[]);
    has_no_keys(&mut others);
    let founds = RunningCommand::begin(&others, &["create-group"]);
    others.wait_until("the wish for keys", |others| !others.trust.heard.is_empty());
    others.trust.tell(&ToApp::AnswerToSettingUp(
        AnswerToSettingUp::NoSecureEnclave,
    ));
    let ended = founds.ends(&mut others);
    assert_eq!(ended, Ended::without_its_end(NO_SECURE_ENCLAVE));
}

#[test]
fn the_computer_is_opened_after_a_question_and_closed_without_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.enclave.nobody_answers_yet();
    let on = RunningCommand::begin(&others, &["access", "on"]);
    others.wait_until("a number for the act", |others| {
        others.trust.numbers_given == 1
    });
    others.steps(100);
    assert!(!others.trust.is_open);
    others.enclave.the_person_answers();
    let ended = on.ends(&mut others);
    assert_eq!(ended, Ended::after_saying(&[ANSWER_HERE, TURNED_ON]));
    let own = others.trust.own.clone();
    let opens = own.widens(Widening::TurnOn, number(1));
    assert_eq!(others.trust.acts, [opens]);
    let digits = own.card.keys().digits();
    let question = format!(
        "다른 기기에서 열기 켜기: {NAME_OF_THIS_COMPUTER} ({digits}). hanji 명령이 요청했어요"
    );
    assert_eq!(others.enclave.questions(), [question]);

    let ended = run(&mut others, &["access", "off"]);
    assert_eq!(ended, Ended::after_saying(&[TURNED_OFF]));
    assert_eq!(*others.trust.last_act(), Act::Narrow(Narrowing::TurnOff));
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn what_stands_so_already_is_told_and_asks_nothing() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let ended = run(&mut others, &["access", "off"]);
    assert_eq!(ended, Ended::after_saying(&[IS_OFF]));
    is_open_to_others(&mut others);
    let ended = run(&mut others, &["access", "on"]);
    assert_eq!(ended, Ended::after_saying(&[IS_ON]));
    assert_eq!(others.trust.acts, []);
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn a_computer_in_no_group_is_not_opened_and_makes_no_keys() {
    let mut others = WorldWithOthers::of(&[]);
    for has_keys in [true, false] {
        if !has_keys {
            has_no_keys(&mut others);
        }
        let ended = run(&mut others, &["access", "on"]);
        assert_eq!(ended, Ended::without_its_end(CLOSED_WITHOUT_A_GROUP));
    }
    assert_eq!(others.trust.heard, []);
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn the_list_names_the_computer_and_each_group_with_its_other_members() {
    let (mut others, add, mut new) = adds_a_device_that_was_invited();
    new.cancels(&others);
    new.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    add.ends(&mut others);
    let colleague = founds_an_organization_with_a_colleague(&mut others);
    let personal = others.trust.personal.as_ref().map(Record::group).unwrap();
    let organization = others.trust.organization.as_ref().unwrap().group();
    let at_work = others.computer(AT_WORK).device.card().keys().digits();
    for is_open in [false, true] {
        others.trust.is_open = is_open;
        others.trust.tell_everything();
        others.steps(2);
        let ended = run(&mut others, &["list"]);
        let expected = [
            NAME_OF_THIS_COMPUTER,
            &digits_of_this_computer(&others),
            if is_open { IS_ON } else { IS_OFF },
            &format!("내 기기: {}", identity_of(personal)),
            &format!("- {AT_WORK} ({at_work})"),
            &format!(
                "- {LAPTOP} ({}). {NOT_JOINED}",
                new.device.card().keys().digits()
            ),
            &format!("플랜드: {}", identity_of(organization)),
            &format!("- {OF_A_COLLEAGUE} ({})", colleague.card().keys().digits()),
        ];
        assert_eq!(ended, Ended::after_saying(&expected));
    }
}

#[test]
fn the_list_of_a_computer_in_no_group_says_so() {
    let mut others = WorldWithOthers::of(&[]);
    let ended = run(&mut others, &["list"]);
    let expected = [
        NAME_OF_THIS_COMPUTER,
        &digits_of_this_computer(&others),
        IS_OFF,
        IN_NO_GROUP,
    ];
    assert_eq!(ended, Ended::after_saying(&expected));
    has_no_keys(&mut others);
    let ended = run(&mut others, &["list"]);
    let expected = [NAME_OF_THIS_COMPUTER, IN_NO_GROUP];
    assert_eq!(ended, Ended::after_saying(&expected));
}

#[test]
fn the_computer_is_set_up_anew_only_with_the_option_that_says_what_is_lost() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    founds_an_organization_with_a_colleague(&mut others);
    let ended = run(&mut others, &["reset"]);
    assert_eq!(ended, Ended::without_its_end(NEEDS_THE_OPTION));
    assert_eq!(others.trust.heard, []);

    let reset = RunningCommand::begin(&others, &["reset", "--lose-groups"]);
    others.wait_until("the wish for new keys", |others| {
        !others.trust.heard.is_empty()
    });
    let asked = FromApp::SetUp(SetUp {
        gives_up_its_groups: true,
    });
    assert_eq!(others.trust.heard, [asked]);
    others
        .trust
        .tell(&ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
    others.steps(100);
    let renewed = Device::named(NAME_OF_THIS_COMPUTER, 99);
    let keys = renewed.card().keys();
    others.trust.keys = OwnKeys::Made(keys.to_bytes());
    others.trust.personal = None;
    others.trust.organization = None;
    others.trust.tell_everything();
    let ended = reset.ends(&mut others);
    let digits = format!("이 컴퓨터의 숫자: {}", keys.digits());
    let expected = [LEAVES_ITS_GROUPS, SET_UP_ANEW, &digits];
    assert_eq!(ended, Ended::after_saying(&expected));
    assert_eq!(others.enclave.questions(), [""; 0]);
}
