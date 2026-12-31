#![cfg(test)]

use hanji_channel::Code;
use hanji_protocol::trust::{AnswerToSettingUp, FromApp, PairingResult, SetUp, ToApp};
use hanji_protocol::versions::{SPOKEN, Versions};
use hanji_trust::{GroupKind, Widening};

use super::device::Device;
use super::pairing::{ApprovingDevice, results};
use super::shell_of_a_test::{Ended, RunningCommand, run};
use super::trusting::{is_open_to_others, number};
use super::world_with_others::{AT_WORK, WorldWithOthers, record_founded_by};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::tabs;

const WAITS_FOR_THE_APPROVAL: &str = "다른 기기에서 추가를 확인하면 이어서 참여할 수 있어요";
const OPENS_FOR_THE_GROUP: &str =
    "참여하면 이 그룹의 기기에서 이 컴퓨터를 열 수 있게 다른 기기에서 열기도 켜요";
const OPENS_WHILE_IT_IS_ON: &str =
    "참여하면 다른 기기에서 열기가 켜져 있는 동안 이 그룹의 기기에서 이 컴퓨터를 열 수 있어요";
const ANSWER_HERE: &str = "이 컴퓨터의 화면에서 확인해 주세요";
const JOINED: &str = "내 기기에 참여했어요. 회사 맥에서 추가했어요";
const JOINED_THE_ORGANIZATION: &str = "플랜드에 참여했어요. 회사 맥에서 추가했어요";
const TURNED_ON: &str = "다른 기기에서 열기를 켰어요";
const TURNED_OFF_BY_JOINING: &str =
    "내 기기에 참여해서 다른 기기에서 열기를 껐어요. 이 컴퓨터를 열 수 있게 하려면 다시 켜 주세요";
const LEFT_AS_IT_WAS: &str = "조직에 참여해서 다른 기기에서 열기는 켜지 않고 그대로 뒀어요";
const JOINED_ALREADY: &str = "이 컴퓨터는 이미 내 기기에 있어요. 다른 그룹에 참여하려면 먼저 hanji device reset을 실행하고, 조직의 코드면 hanji device join --organization을 실행해 주세요";
const CODE_IS_WRONG: &str = "코드가 맞지 않아요. 다시 확인해 주세요";
const NOT_APPROVED: &str = "다른 기기에서 추가를 취소했어요";
const HOLDER_IS_OLDER: &str = "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. hanji를 종료하고 다시 열어 주세요";

pub(super) fn joins_with(
    others: &mut WorldWithOthers,
    (kind, options): (GroupKind, &[&str]),
) -> (RunningCommand, ApprovingDevice) {
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (kind, &[]));
    let code = Code::draw(412).unwrap();
    let shown = code.shown();
    let words: Vec<&str> = ["join"]
        .into_iter()
        .chain(options.iter().copied())
        .chain([shown.as_str()])
        .collect();
    let rooms_before = others.relay.count_of_the_rooms;
    let join = RunningCommand::begin(others, &words);
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > rooms_before
    });
    let other = ApprovingDevice::gave_the_code(others, (code, (device, record)));
    (join, other)
}

fn ends_joined(
    others: &mut WorldWithOthers,
    (join, mut other): (RunningCommand, ApprovingDevice),
) -> (Ended, ApprovingDevice) {
    other.goes_on_until(others, |other, _| other.has_joined);
    (join.ends(others), other)
}

fn invites_to(group: &str, other: &ApprovingDevice) -> String {
    let digits = other.device.card().keys().digits();
    format!("{AT_WORK} ({digits})에서 보낸 {group}에 참여할까요?")
}

fn digits_of_this_computer(others: &WorldWithOthers) -> String {
    let digits = others.trust.own.card.keys().digits();
    format!("이 컴퓨터의 숫자: {digits}")
}

#[test]
fn a_computer_joins_and_is_opened_by_one_question() {
    let mut others = WorldWithOthers::of(&[]);
    let joining = joins_with(&mut others, (GroupKind::Personal, &[]));
    let (ended, other) = ends_joined(&mut others, joining);
    let digits_of_this = digits_of_this_computer(&others);
    let expected = [
        digits_of_this.as_str(),
        WAITS_FOR_THE_APPROVAL,
        &invites_to("내 기기", &other),
        OPENS_FOR_THE_GROUP,
        ANSWER_HERE,
        JOINED,
        TURNED_ON,
    ];
    assert_eq!(ended, Ended::after_saying(&expected));
    let digits = other.device.card().keys().digits();
    let question = format!(
        "내 기기 참여, 다른 기기에서 열기 켜기: {AT_WORK} ({digits}). hanji 명령이 요청했어요"
    );
    assert_eq!(others.enclave.questions(), [question]);
    let act = Widening::JoinAndTurnOn(other.record.to_bytes());
    let own = others.trust.own.clone();
    assert_eq!(others.trust.acts, [own.widens(act, number(1))]);
    assert_eq!(results(&others), [PairingResult::Joined]);
    assert!(others.trust.is_open);
}

#[test]
fn a_computer_that_is_to_stay_closed_joins_alone() {
    for is_open_before in [false, true] {
        let mut others = WorldWithOthers::of(&[]);
        others.trust.is_open = is_open_before;
        others.trust.tell_everything();
        others.steps(2);
        let joining = joins_with(&mut others, (GroupKind::Personal, &["--closed"]));
        let (ended, other) = ends_joined(&mut others, joining);
        let digits_of_this = digits_of_this_computer(&others);
        let invited = invites_to("내 기기", &other);
        let mut expected = vec![
            digits_of_this.as_str(),
            WAITS_FOR_THE_APPROVAL,
            &invited,
            OPENS_WHILE_IT_IS_ON,
            ANSWER_HERE,
            JOINED,
        ];
        expected.extend(is_open_before.then_some(TURNED_OFF_BY_JOINING));
        assert_eq!(ended, Ended::after_saying(&expected));
        let digits = other.device.card().keys().digits();
        let question = format!("내 기기 참여: {AT_WORK} ({digits}). hanji 명령이 요청했어요");
        assert_eq!(others.enclave.questions(), [question]);
        assert!(!others.trust.is_open);
    }
}

#[test]
fn the_option_that_leaves_the_computer_closed_stands_after_the_code_too() {
    let mut others = WorldWithOthers::of(&[]);
    let code = Code::draw(412).unwrap();
    let shown = code.shown();
    let words: Vec<&str> = ["join"]
        .into_iter()
        .chain(shown.split(' '))
        .chain(["--closed"])
        .collect();
    let join = RunningCommand::begin(&others, &words);
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > 0
    });
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let other = ApprovingDevice::gave_the_code(&others, (code, (device, record)));
    let (ended, _) = ends_joined(&mut others, (join, other));
    assert_eq!(ended.status, Some(0));
    assert!(ended.lines.contains(&OPENS_WHILE_IT_IS_ON.to_owned()));
    assert!(!others.trust.is_open);
}

#[test]
fn the_code_of_an_organization_leaves_the_opening_of_the_computer_as_it_was() {
    let ways: [&[&str]; 3] = [&[], &["--closed"], &["--organization"]];
    for options in ways {
        for is_open_before in [false, true] {
            let mut others = WorldWithOthers::of(&[]);
            others.trust.is_open = is_open_before;
            others.trust.tell_everything();
            others.steps(2);
            let joining = joins_with(&mut others, (GroupKind::Organization, options));
            let (ended, other) = ends_joined(&mut others, joining);
            let digits_of_this = digits_of_this_computer(&others);
            let expected = [
                digits_of_this.as_str(),
                WAITS_FOR_THE_APPROVAL,
                &invites_to("플랜드", &other),
                ANSWER_HERE,
                JOINED_THE_ORGANIZATION,
                LEFT_AS_IT_WAS,
            ];
            assert_eq!(ended, Ended::after_saying(&expected), "{options:?}");
            assert_eq!(others.trust.is_open, is_open_before);
            assert_eq!(others.enclave.questions().len(), 1);
        }
    }
}

#[test]
fn a_computer_in_its_own_group_enters_a_room_for_an_organization_alone() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let shown = Code::draw(412).unwrap().shown();
    let ended = run(&mut others, &["join", &shown]);
    assert_eq!(ended, Ended::without_its_end(JOINED_ALREADY));
    assert_eq!(others.relay.count_of_the_rooms, 0);

    let (join, mut other) = joins_with(&mut others, (GroupKind::Personal, &["--organization"]));
    other.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    let ended = join.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{JOINED_ALREADY}\n"));
    assert_eq!(others.enclave.questions(), [""; 0]);
    assert_eq!(others.trust.acts, []);

    let joining = joins_with(&mut others, (GroupKind::Organization, &["--organization"]));
    let (ended, _) = ends_joined(&mut others, joining);
    assert_eq!(ended.status, Some(0));
    assert!(others.trust.personal.is_some());
    assert!(others.trust.organization.is_some());
}

#[test]
fn a_computer_without_keys_gets_them_before_it_enters_the_room() {
    let mut others = WorldWithOthers::of(&[]);
    let made = std::mem::take(&mut others.trust.keys);
    others.trust.tell_everything();
    others.steps(2);
    let code = Code::draw(412).unwrap();
    let join = RunningCommand::begin(&others, &["join", &code.shown()]);
    others.wait_until("the wish for keys", |others| !others.trust.heard.is_empty());
    let asked = FromApp::SetUp(SetUp {
        gives_up_its_groups: false,
    });
    assert_eq!(others.trust.heard, [asked]);
    assert_eq!(others.relay.count_of_the_rooms, 0);
    others
        .trust
        .tell(&ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
    others.trust.keys = made;
    others.trust.tell_everything();
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > 0
    });
    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let other = ApprovingDevice::gave_the_code(&others, (code, (device, record)));
    let (ended, _) = ends_joined(&mut others, (join, other));
    assert_eq!(ended.status, Some(0));
    assert_eq!(others.enclave.questions().len(), 1);
}

#[test]
fn a_wrong_code_is_told_as_the_window_tells_it() {
    let mut others = WorldWithOthers::of(&[]);
    let shown = Code::draw(412).unwrap().shown().to_string();
    let last = shown.chars().last().unwrap();
    let another = if last == '0' { "1" } else { "0" };
    let typed = format!("{}{another}", shown.strip_suffix(last).unwrap());
    let ended = run(&mut others, &["join", &typed]);
    assert_eq!(ended, Ended::without_its_end(CODE_IS_WRONG));
    assert_eq!(others.relay.count_of_the_guests, 0);

    let device = Device::named(AT_WORK, 80);
    let record = record_founded_by(&device, (GroupKind::Personal, &[]));
    let join = RunningCommand::begin(&others, &["join", &shown]);
    others.wait_until("the room of the code", |others| {
        others.relay.count_of_the_rooms > 0
    });
    let of_another_code = Code::draw(412).unwrap();
    let mut other = ApprovingDevice::gave_the_code(&others, (of_another_code, (device, record)));
    other.goes_on_until(&mut others, |_, others| !results(others).is_empty());
    let ended = join.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{CODE_IS_WRONG}\n"));
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn a_computer_that_the_other_person_does_not_approve_asks_nothing() {
    let mut others = WorldWithOthers::of(&[]);
    let (join, mut other) = joins_with(&mut others, (GroupKind::Personal, &[]));
    other.withholds_the_record = true;
    other.goes_on_until(&mut others, |other, _| other.has_approved);
    other.refuses(&others);
    let ended = join.ends(&mut others);
    assert_eq!(ended.status, Some(1));
    assert_eq!(ended.problems, format!("{NOT_APPROVED}\n"));
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn beside_a_holder_of_the_version_before_a_computer_joins_only_when_it_stays_closed() {
    let mut holder = HolderOfATest::with(tabs(2));
    holder.spoken = Versions {
        highest: SPOKEN.highest - 1,
        ..SPOKEN
    };
    let mut others = WorldWithOthers::beside(holder, &[]);
    is_open_to_others(&mut others);
    let shown = Code::draw(412).unwrap().shown();
    let ended = run(&mut others, &["join", &shown]);
    assert_eq!(ended, Ended::without_its_end(HOLDER_IS_OLDER));
    assert_eq!(others.relay.count_of_the_rooms, 0);
    let joining = joins_with(&mut others, (GroupKind::Personal, &["--closed"]));
    let (ended, _) = ends_joined(&mut others, joining);
    assert_eq!(ended.status, Some(0));
}
