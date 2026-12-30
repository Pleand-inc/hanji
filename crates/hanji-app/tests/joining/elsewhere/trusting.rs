#![cfg(test)]

use std::slice;
use std::time::{Duration, Instant};

use hanji_protocol::trust::{
    ActRefusal, AnswerToAnAct, AnswerToSettingUp, FromApp, LogOfAccess, OpenRemoval, OwnKeys,
    SetUp, StandingOfARelay, StatementIdentity, ToApp, TrustOnDisk,
};
use hanji_trust::{Act, ActNumber, Body, DeviceId, GroupKind, Narrowing, Record, Widening};

use super::clocks_of_a_test::seconds;
use super::device::{Device, GROUP_OF_A_FOUNDING, approve, remove};
use super::trust_of_a_test::identity;
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers};
use crate::world::NAME_OF_THIS_COMPUTER;

pub(super) const OF_A_COLLEAGUE: &str = "지수의 맥";
pub(super) const IS_ON: &str = "다른 기기에서 열기가 켜져 있어요";
pub(super) const IS_OFF: &str = "다른 기기에서 열기가 꺼져 있어요";
pub(super) const LET_IN: &str = "이 컴퓨터를 열 수 있는 조직의 기기";
const NOT_ANSWERED: &str = "적용됐는지 확인하지 못했어요. 잠시 뒤에 다시 시도해 주세요";
const IN_FORCE_AND_NOT_SAVED: &str = "적용했지만 저장하지 못했어요. 저장하기 전에 컴퓨터나 hanji가 다시 시작하면 적용이 풀려요. 디스크 공간을 확인해 주세요";
const KEYS_ARE_GONE: &str =
    "이 컴퓨터에서 만든 키를 더 쓸 수 없어서 적용하지 못했어요. 연결 설정을 새로 해 주세요";
const SET_UP_ANEW: &str = "연결 설정 새로 하기";
const LONGER_THAN_AN_ANSWER_TAKES: Duration = Duration::from_secs(11);
const AN_HOUR: Duration = Duration::from_hours(1);

pub(super) fn number(given: u8) -> ActNumber {
    ActNumber::from_bytes([given; 16])
}

pub(super) fn founds_an_organisation_with_a_colleague(others: &mut WorldWithOthers) -> Device {
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = &others.trust.own;
    let founding = (GROUP_OF_A_FOUNDING, own.founding(GroupKind::Organisation));
    let at = seconds() - 60;
    let mut record = Record::founded_by(own.states(founding, (at, number(200)))).unwrap();
    let approval = (record.group(), approve(colleague.card()));
    record.take(vec![own.states(approval, (at + 1, number(201)))]);
    others.trust.organisation = Some(record);
    others.trust.tell_everything();
    others.steps(2);
    colleague
}

pub(super) fn is_open_to_others(others: &mut WorldWithOthers) {
    others.trust.is_open = true;
    others.trust.tell_everything();
    others.steps(2);
}

pub(super) fn last_body(others: &WorldWithOthers) -> &Body {
    let Act::State(statement) = others.trust.last_act() else {
        panic!("{:?} is no statement", others.trust.last_act());
    };
    statement.body()
}

fn named(others: &WorldWithOthers, act: &str, device: &Device) -> Vec<String> {
    let name = device.card().name();
    assert_ne!(name, others.trust.own.card.name());
    vec![format!("{act}: {name} ({})", device.card().keys().digits())]
}

#[test]
fn each_act_that_widens_goes_signed_to_the_own_holder_after_a_question() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    others.attach_to(AT_WORK);
    others.open_the_list();

    others.press("켜기");
    others.act_until_done();
    let own = others.trust.own.clone();
    assert_eq!(
        *others.trust.last_act(),
        own.widens(Widening::TurnOn, number(1))
    );
    let digits = own.card.keys().digits();
    assert_eq!(
        others.enclave.questions(),
        [format!(
            "다른 기기에서 열기 켜기: {NAME_OF_THIS_COMPUTER} ({digits})"
        )]
    );
    assert!(others.panel_shows(IS_ON));

    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("이 컴퓨터 열게 하기");
    assert!(others.panel_shows(&colleague.card().keys().digits()));
    others.press("이 컴퓨터 열게 하기");
    others.act_until_done();
    assert_eq!(
        *others.trust.last_act(),
        own.widens(Widening::LetIn(colleague.id()), number(2))
    );
    let question = named(&others, "이 컴퓨터 열게 하기", &colleague);
    assert_eq!(others.enclave.questions(), question);

    assert!(others.shows(AT_WORK));
    let personal = others.trust.personal.as_ref().unwrap().to_give();
    let went_there = &others.computer(AT_WORK).statements;
    assert!(
        went_there
            .iter()
            .all(|statement| personal.contains(statement))
    );
}

#[test]
fn each_statement_goes_signed_to_the_own_holder_after_a_question() {
    let mut others = WorldWithOthers::of(&[]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    others.open_the_list();

    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("관리자로 지정");
    others.act_until_done();
    assert_eq!(*last_body(&others), Body::MakeAdministrator(colleague.id()));
    let question = named(&others, "관리자로 지정", &colleague);
    assert_eq!(others.enclave.questions(), question);

    others.open_the_list();
    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("조직에서 제거");
    others.press("제거");
    others.act_until_done();
    assert_eq!(*last_body(&others), remove(colleague.id()));
    let question = named(&others, "제거", &colleague);
    assert_eq!(others.enclave.questions(), question);
    assert!(!others.panel_shows(OF_A_COLLEAGUE));
}

#[test]
fn each_act_that_narrows_goes_unsigned_and_without_a_question() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    let at_work = others.device(AT_WORK);
    others.trust.let_in = vec![colleague.id()];
    others.trust.attached = vec![at_work];
    is_open_to_others(&mut others);
    others.open_the_list();
    for (button, act) in [
        ("연결 끊기", Narrowing::EndChannel(at_work)),
        ("목록에서 빼기", Narrowing::TakeOff(colleague.id())),
        ("끄기", Narrowing::TurnOff),
    ] {
        others.press(button);
        others.act_until_done();
        assert_eq!(*others.trust.last_act(), Act::Narrow(act));
        let labels = others.panel();
        assert!(!labels.iter().any(|label| label == button), "{labels:?}");
    }
    assert!(others.panel_shows(IS_OFF));
    assert_eq!(others.trust.numbers_given, 0);
    assert_eq!(others.enclave.questions(), [""; 0]);
}

#[test]
fn a_question_that_nobody_confirms_signs_nothing_and_does_not_come_back() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.enclave.nobody_confirms();
    others.open_the_list();
    others.press("켜기");
    others.wait_until("a number for the act", |others| {
        others.trust.numbers_given == 1
    });
    others.steps(300);
    assert_eq!(others.trust.acts, []);
    assert_eq!(others.trust.numbers_given, 1);
    assert!(others.panel_shows(IS_OFF));
}

#[test]
fn an_act_with_keys_that_are_gone_says_to_set_the_computer_up_anew() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.enclave.holds_the_keys_no_more();
    others.open_the_list();
    others.press("켜기");
    others.wait_for_the_notice(KEYS_ARE_GONE);
    assert_eq!(others.trust.acts, []);
    assert!(others.panel_shows(IS_OFF));
    assert!(others.panel_shows(SET_UP_ANEW));
}

#[test]
fn a_refused_act_is_told_with_its_reason_and_not_shown_as_done() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.open_the_list();
    for (refusal, text) in [
        (
            ActRefusal::NotSigned,
            "이 컴퓨터에서 확인한 요청이 아니라서 적용하지 못했어요. 다시 시도해 주세요",
        ),
        (
            ActRefusal::NumberNotValid,
            "확인이 만료돼서 적용하지 못했어요. 다시 시도하고 1분 안에 확인해 주세요",
        ),
        (
            ActRefusal::NotAllowedToSign,
            "조직의 관리자만 할 수 있어요. 관리자에게 요청해 주세요",
        ),
        (
            ActRefusal::NotAMember,
            "이 그룹에 없는 기기라서 적용하지 못했어요. 기기 목록을 다시 확인해 주세요",
        ),
        (
            ActRefusal::RecordNotValid,
            "받은 그룹 정보가 맞지 않아서 참여하지 못했어요. 새 코드로 다시 시도해 주세요",
        ),
        (
            ActRefusal::AlreadyInAGroup,
            "이미 다른 그룹에 참여한 컴퓨터예요. 그룹을 바꾸려면 이 컴퓨터의 연결 설정을 새로 해 주세요",
        ),
        (
            ActRefusal::DeviceWasRemoved,
            "그룹에서 제거한 기기예요. 그 기기에서 연결 설정을 새로 하면 다시 추가할 수 있어요",
        ),
        (
            ActRefusal::NameNotAllowed,
            "이름은 1자부터 64자까지 쓸 수 있어요. 이름을 바꿔 주세요",
        ),
        (
            ActRefusal::GroupIsFull,
            "한 그룹에는 기기를 64대까지 추가할 수 있어요. 쓰지 않는 기기를 제거해 주세요",
        ),
        (
            ActRefusal::RecordIsFull,
            "이 그룹에는 더 추가할 수 없어요. 새 그룹을 만들어 주세요",
        ),
        (
            ActRefusal::NotSaved,
            "저장하지 못해서 적용하지 못했어요. 디스크 공간을 확인하고 다시 시도해 주세요",
        ),
    ] {
        others.trust.answers_with = Some(AnswerToAnAct::Refused(refusal));
        others.press("끄기");
        others.wait_for_the_notice(text);
        assert!(others.panel_shows(IS_ON));
    }
    assert_eq!(others.trust.acts.len(), 11);
}

#[test]
fn an_act_without_an_answer_is_not_shown_as_done() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.trust.answers_with = None;
    others.open_the_list();
    others.press("끄기");
    others.act_until_done();
    others.time_passes(LONGER_THAN_AN_ANSWER_TAKES);
    others.wait_for_the_notice(NOT_ANSWERED);
    assert!(others.panel_shows(IS_ON));
    assert_eq!(others.trust.acts.len(), 1);
}

#[test]
fn an_act_that_gets_no_number_or_no_answer_is_told_and_done_again_by_the_person_alone() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.trust.answers_with = None;
    others.open_the_list();
    for (gives_a_number, asked_and_handed_over) in [(false, (1, 0)), (true, (2, 1))] {
        others.trust.gives_a_number = gives_a_number;
        others.press("켜기");
        others.wait_until("what the app asks for", |others| {
            (others.trust.numbers_asked_for, others.trust.acts.len()) == asked_and_handed_over
        });
        others.time_passes(LONGER_THAN_AN_ANSWER_TAKES);
        others.wait_for_the_notice(NOT_ANSWERED);
        assert!(others.panel_shows(IS_OFF));

        others.time_passes(AN_HOUR);
        others.steps(100);
        assert_eq!(others.world.notice(), None);
        let later = (others.trust.numbers_asked_for, others.trust.acts.len());
        assert_eq!(later, asked_and_handed_over);
        assert!(others.panel_shows(IS_OFF));
    }
}

#[test]
fn nothing_of_trust_is_shown_as_present_without_the_own_holder() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.trust.end();
    others.steps(3);
    others.open_the_list();
    let labels = others.panel();
    assert!(labels.contains(
        &"지금 누가 보고 있는지, 다른 기기에서 열기가 켜져 있는지 알 수 없어요. 이 컴퓨터의 터미널과 다시 연결되면 보여 드릴게요".to_owned()
    ));
    assert!(!labels.iter().any(|label| label == IS_ON || label == IS_OFF));
    is_open_to_others(&mut others);
    others.trust.begin();
    others.wait_until("the holder again", |others| others.trust.is_reached());
    others.steps(2);
    assert!(others.panel_shows(IS_ON));
}

#[test]
fn an_act_that_is_not_saved_is_told_until_it_is() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    others.trust.on_disk = TrustOnDisk::NotSaved;
    others.trust.answers_with = Some(AnswerToAnAct::AcceptedAndNotSaved);
    others.open_the_list();
    others.press("끄기");
    others.wait_for_the_notice(IN_FORCE_AND_NOT_SAVED);
    assert!(others.panel_shows(IS_OFF));
    others.trust.on_disk = TrustOnDisk::Saved;
    others.trust.tell_everything();
    others.steps(2);
    assert_eq!(others.world.notice(), None);
}

#[test]
fn a_device_that_is_taken_off_the_list_and_not_saved_is_gone_from_it_and_told_so() {
    let mut others = WorldWithOthers::of(&[]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    others.trust.let_in = vec![colleague.id()];
    others.trust.tell_everything();
    others.steps(2);
    others.trust.on_disk = TrustOnDisk::NotSaved;
    others.trust.answers_with = Some(AnswerToAnAct::AcceptedAndNotSaved);
    others.open_the_list();
    assert!(others.panel_shows(LET_IN));
    others.press("목록에서 빼기");
    others.act_until_done();
    others.wait_for_the_notice(IN_FORCE_AND_NOT_SAVED);
    assert!(!others.panel_shows(LET_IN));
    assert!(!others.panel_shows("목록에서 빼기"));
}

#[test]
fn an_attached_device_is_named_while_it_is_attached_and_whatever_the_window_shows() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    others.attach_to(AT_WORK);
    let laptop = others.device(LAPTOP);
    for (attached, notice) in [
        (vec![laptop], Some("집 맥북에서 보고 있어요")),
        (Vec::new(), None),
    ] {
        others.trust.attached = attached;
        others.trust.tell_everything();
        others.steps(2);
        assert_eq!(others.world.notice(), notice);
    }
}

#[test]
fn a_colleague_that_opens_this_computer_is_named_within_a_second_while_another_is_shown() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    others.attach_to(AT_WORK);
    let opened = Instant::now();
    others
        .trust
        .tell(&ToApp::Attached(vec![identity(colleague.id())]));
    others.wait_for_the_notice("지수의 맥에서 보고 있어요");
    assert!(opened.elapsed() < Duration::from_secs(1));
    assert!(others.shows(AT_WORK));
}

pub(super) fn open_removal(removed: DeviceId, waited: Vec<DeviceId>) -> OpenRemoval {
    OpenRemoval {
        statement: StatementIdentity([3; 32]),
        removed: identity(removed),
        is_at_the_relay: false,
        members_that_did_not_tell: waited.into_iter().map(identity).collect(),
    }
}

#[test]
fn a_removal_is_shown_as_open_until_every_computer_has_it() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    let (at_work, laptop) = (others.device(AT_WORK), others.device(LAPTOP));
    others.trust.removals = vec![open_removal(laptop, vec![at_work])];
    others.states(AT_WORK, remove(laptop));
    others.wait_for_the_notice("다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요");
    others.open_the_list();
    let is_open = "회사 맥은 집 맥북의 제거를 아직 알리지 않았어요. 집 맥북에서 그 컴퓨터를 아직 열 수 있어요. 그 컴퓨터에서 직접 다른 기기에서 열기를 끌 수 있어요";
    assert!(others.panel_shows(is_open));
    others.trust.removals.clear();
    others.trust.tell_everything();
    others.wait_for_the_notice("집 맥북은 모든 컴퓨터에서 제거됐어요");
    assert!(!others.panel_shows(is_open));
}

#[test]
fn a_removed_computer_is_told_so_and_lists_the_group_no_longer() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let own = others.trust.own.id();
    others.states(AT_WORK, remove(own));
    others.wait_for_the_notice(
        "이 컴퓨터는 내 기기에서 제거됐어요. 다시 연결하려면 연결 설정을 새로 해 주세요",
    );
    others.open_the_list();
    let labels = others.panel();
    assert!(!labels.iter().any(|label| label == AT_WORK));
    assert!(labels.iter().any(|label| label == "연결 설정 새로 하기"));
}

#[test]
fn the_screen_of_a_removal_lists_what_the_device_let_in() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    others.open_the_list();
    others.press_beside(AT_WORK, "관리");
    others.press("내 기기에서 제거");
    let entry = |labels: &[String]| {
        let mut entries = labels
            .iter()
            .filter(|label| label.starts_with("집 맥북 추가. "));
        entries.next().cloned().unwrap()
    };
    let labels = others.panel();
    assert!(entry(&labels).ends_with("함께 제거해요"), "{labels:?}");
    others.press_beside("집 맥북 추가. ", "남기기");
    let labels = others.panel();
    assert!(entry(&labels).ends_with("남겨요"), "{labels:?}");
    others.press("취소");
    assert_eq!(others.trust.acts, []);
}

#[test]
fn the_only_administrator_is_told_so_in_the_list_and_before_it_leaves() {
    let mut others = WorldWithOthers::of(&[]);
    founds_an_organisation_with_a_colleague(&mut others);
    others.open_the_list();
    assert!(others.panel_shows(
        "이 컴퓨터가 하나뿐인 관리자예요. 이 컴퓨터를 잃어버리면 아무도 기기를 추가할 수 없어요. 다른 기기의 관리에서 관리자로 지정해 주세요"
    ));
    others.press("조직에서 나가기");
    let labels = others.panel();
    assert!(labels.contains(
        &"이 컴퓨터가 하나뿐인 관리자예요. 나가면 아무도 기기를 추가하거나 연장할 수 없고, 모든 자리가 90일 안에 끝나요. 나가기 전에 다른 기기를 관리자로 지정해 주세요".to_owned()
    ));
    others.press_beside(OF_A_COLLEAGUE, "관리자로 지정");
    others.act_until_done();
    assert!(matches!(last_body(&others), Body::MakeAdministrator(_)));
}

#[test]
fn a_device_removed_from_the_own_devices_alone_is_offered_for_the_organisation() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let at_work = others.computer(AT_WORK).device.person.clone();
    founds_an_organisation_with_a_colleague(&mut others);
    let record = others.trust.organisation.as_mut().unwrap();
    let approval = (record.group(), approve(&at_work.card));
    let approved = others.trust.own.states(approval, (seconds(), number(202)));
    record.take(vec![approved]);
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    others.press_beside(AT_WORK, "관리");
    others.press("내 기기에서 제거");
    others.press("제거");
    others.act_until_done();
    let labels = others.panel();
    assert!(labels.contains(
        &"회사 맥은 아직 플랜드의 기기라서, 거기에서 이 기기를 추가한 컴퓨터를 열 수 있어요. 플랜드의 관리자가 제거해야 해요".to_owned()
    ));
    assert!(labels.iter().any(|label| label == "조직에서 제거"));
}

#[test]
fn the_app_says_while_the_openings_are_not_logged() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.trust.log_of_access = LogOfAccess::LinesAreDropped;
    others.trust.tell_everything();
    others.wait_for_the_notice(
        "다른 기기의 접속 기록을 저장하지 못하고 있어요. 디스크 공간과 폴더 권한을 확인해 주세요",
    );
    others.trust.log_of_access = LogOfAccess::Written;
    others.trust.tell_everything();
    others.steps(2);
    assert_eq!(others.world.notice(), None);
}

#[test]
fn the_list_says_that_the_relay_does_not_take_the_group() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let refused = StandingOfARelay::Refused("group not admitted".to_owned());
    others.trust.tell_of_the_relay(GroupKind::Personal, refused);
    others.steps(2);
    others.open_the_list();
    assert!(others.panel_shows(
        "중계 서버가 이 그룹을 받지 않아요. 중계 서버를 운영하는 사람에게 이 그룹을 추가해 달라고 요청해 주세요"
    ));
}

#[test]
fn a_device_founds_a_group_of_each_kind() {
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    others.press("내 기기 만들기");
    others.act_until_done();
    others.press("조직 만들기");
    others.world.confirm("플랜드");
    others.press("만들기");
    others.act_until_done();
    let digits = others.trust.own.card.keys().digits();
    assert_eq!(
        others.enclave.questions(),
        [
            format!("내 기기 만들기: {NAME_OF_THIS_COMPUTER} ({digits})"),
            format!("조직 만들기: 플랜드, {NAME_OF_THIS_COMPUTER} ({digits})"),
        ]
    );
    let own = others.trust.own.id();
    let personal = others.trust.personal.as_ref().unwrap();
    let organisation = others.trust.organisation.as_ref().unwrap();
    for record in [personal, organisation] {
        assert_eq!(record.members_at(seconds()).len(), 1);
        assert!(record.admits(own, seconds()));
    }
    assert_eq!(organisation.administrators_at(seconds()), [own]);
    assert_eq!(organisation.founding().name, "플랜드");
}

#[test]
fn a_group_is_founded_with_as_much_of_its_name_as_the_field_takes() {
    let of_1023_bytes = format!("{}e{}a", "a".repeat(61), "\u{301}".repeat(480));
    let of_1025_bytes = format!("{of_1023_bytes}\u{E9}");
    assert_eq!(of_1025_bytes.len(), 1_025);
    let mut others = WorldWithOthers::of(&[]);
    others.open_the_list();
    others.press("조직 만들기");
    others.world.confirm(&of_1025_bytes);
    others.press("만들기");
    others.act_until_done();
    let Body::Found(founding) = last_body(&others) else {
        panic!("{:?} founds nothing", others.trust.last_act());
    };
    assert_eq!(founding.name, of_1023_bytes);
    assert_eq!(others.world.notice(), None);
}

#[test]
fn another_name_of_this_computer_leaves_its_name_in_the_group_as_it_was() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let before = others.trust.personal.as_ref().unwrap().to_bytes();
    others.start_the_app_again_as("jisu-air.local");
    others.attach_to(AT_WORK);
    others.wait_until("the record at the other member", |others| {
        !others.computer(AT_WORK).statements.is_empty()
    });
    let own = others.trust.own.id();
    let statements = &others.computer(AT_WORK).statements;
    let names: Vec<&str> = statements
        .iter()
        .filter_map(|statement| {
            if let Body::Approve(approval) = statement.body()
                && approval.card.identity() == own
            {
                Some(approval.card.name())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(names, [NAME_OF_THIS_COMPUTER]);
    assert_eq!(others.trust.acts, []);
    let after = others.trust.personal.as_ref().unwrap().to_bytes();
    assert_eq!(after, before);
}

#[test]
fn a_computer_without_keys_is_set_up_before_it_founds_a_group() {
    let mut others = WorldWithOthers::of(&[]);
    let made = std::mem::take(&mut others.trust.keys);
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    others.press("내 기기 만들기");
    others.steps(2);
    let asked = FromApp::SetUp(SetUp {
        gives_up_its_groups: false,
    });
    assert_eq!(others.trust.heard, [asked]);
    others
        .trust
        .tell(&ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
    others.trust.keys = made;
    others.trust.tell_everything();
    others.act_until_done();
    assert!(matches!(last_body(&others), Body::Found(_)));
}

#[test]
fn a_set_up_without_an_answer_of_the_enclave_is_told_and_can_be_started_again() {
    let mut others = WorldWithOthers::of(&[]);
    let made = std::mem::take(&mut others.trust.keys);
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    for (answer, count_of_the_presses) in [
        (AnswerToSettingUp::NotMade, 1),
        (AnswerToSettingUp::Done, 2),
    ] {
        others.press("내 기기 만들기");
        others.steps(2);
        assert_eq!(others.trust.heard.len(), count_of_the_presses);
        others.trust.tell(&ToApp::AnswerToSettingUp(answer));
        if count_of_the_presses == 1 {
            others
                .wait_for_the_notice("이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요");
        }
    }
    others.trust.keys = made;
    others.trust.tell_everything();
    others.act_until_done();
    assert!(matches!(last_body(&others), Body::Found(_)));
}

#[test]
fn keys_are_made_anew_only_after_the_person_read_what_is_lost() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organisation_with_a_colleague(&mut others);
    others.trust.let_in = vec![colleague.id()];
    is_open_to_others(&mut others);
    others.open_the_list();
    others.press("연결 설정 새로 하기");
    assert!(others.panel_shows(
        "이 컴퓨터가 내 기기, 플랜드에서 자리를 잃어요. 되돌릴 수 없고, 다시 참여하려면 새 코드가 필요해요"
    ));
    others.press("취소");
    others.steps(2);
    assert_eq!(others.trust.heard, []);
    assert_eq!(others.trust.acts, []);
    for text in ["내 기기", "플랜드", IS_ON, LET_IN] {
        assert!(others.panel_shows(text), "{text}");
    }
    others.press("연결 설정 새로 하기");
    others.press("새로 하기");
    others.steps(2);
    let asked = FromApp::SetUp(SetUp {
        gives_up_its_groups: true,
    });
    assert_eq!(others.trust.heard, [asked]);
    others
        .trust
        .tell(&ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
    others.trust.personal = None;
    others.trust.organisation = None;
    others.trust.let_in.clear();
    others.trust.is_open = false;
    others.trust.tell_everything();
    others.steps(3);
    assert!(others.panel_shows(IS_OFF));
    for text in ["내 기기", "플랜드", AT_WORK, IS_ON, LET_IN] {
        assert!(!others.panel_shows(text), "{text}");
    }
}

#[test]
fn a_computer_without_a_secure_enclave_is_told_so() {
    let mut others = WorldWithOthers::of(&[]);
    others.trust.keys = OwnKeys::NotMade;
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    others.press("내 기기 만들기");
    others.steps(2);
    others.trust.tell(&ToApp::AnswerToSettingUp(
        AnswerToSettingUp::NoSecureEnclave,
    ));
    others.steps(2);
    assert!(
        others.panel_shows("이 컴퓨터에는 Secure Enclave가 없어서 다른 기기와 연결할 수 없어요")
    );
    others.press("닫기");
    others.world.type_text("ls");
    assert_eq!(others.world.holder.typed_into(10), b"ls");
}

#[test]
fn a_removal_that_another_member_told_in_the_channel_goes_to_the_own_holder() {
    let mut others = WorldWithOthers::of(&[AT_WORK, LAPTOP]);
    others.attach_to(AT_WORK);
    let laptop = others.device(LAPTOP);
    let group = others.trust.personal.as_ref().unwrap().group();
    let removal = others
        .computer(AT_WORK)
        .device
        .states_elsewhere(group, (remove(laptop), seconds()));
    others
        .computer_mut(AT_WORK)
        .takes_statements_along(slice::from_ref(&removal));
    others.wait_until("the statements of a member", |others| {
        !others.trust.heard.is_empty()
    });
    let FromApp::StatementsOfAMember(told) = &others.trust.heard[0] else {
        panic!("{:?} is no statement of a member", others.trust.heard);
    };
    assert_eq!(told.member, identity(others.device(AT_WORK)));
    assert_eq!(hanji_trust::statements_in(&told.statements), [removal]);
}

#[test]
fn the_other_computer_gets_the_record_when_its_channel_opens() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.attach_to(AT_WORK);
    let record = others.trust.personal.as_ref().unwrap().to_give();
    others.wait_until("the statements of the group", |others| {
        others.computer(AT_WORK).statements.len() == record.len()
    });
    assert_eq!(others.computer(AT_WORK).statements, record);
}
