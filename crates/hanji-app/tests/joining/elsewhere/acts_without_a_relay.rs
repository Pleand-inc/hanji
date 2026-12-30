#![cfg(test)]

use hanji_protocol::trust::{
    AnswerToSettingUp, FromApp, OpenRemoval, OwnKeys, SetUp, StatementIdentity, ToApp,
};
use hanji_trust::{Act, Body, DeviceId, GroupKind, Narrowing, Widening};

use super::changed_relays::assert_that_nobody_comes_in_an_hour;
use super::clocks_of_a_test::seconds;
use super::device::{Device, approve, remove};
use super::named_relays::NAME_OF_THE_RELAY;
use super::presses_without_a_relay::NO_RELAY;
use super::renewing::administers_places_approved;
use super::trusting::{
    IS_OFF, LET_IN, OF_A_COLLEAGUE, founds_an_organization_with_a_colleague, is_open_to_others,
    last_body, number, open_removal,
};
use super::world_with_others::{AT_WORK, LAPTOP, WorldWithOthers, record_founded_by};

const REMOVAL_IS_NOT_TOLD: &str = "다른 컴퓨터는 아직 이 제거를 몰라요. 연결되면 바로 알릴게요";
const CHANGE_IS_NOT_TOLD: &str = "다른 컴퓨터는 아직 이 변경을 몰라요. 연결되면 바로 알릴게요";
const WITH_A_PLACE_THAT_ENDS_SOON: &str = "70일 전의 맥";

pub(super) fn the_last_act_waits_as_the_removal_of(
    removed: DeviceId,
    others: &mut WorldWithOthers,
) {
    let Act::State(statement) = others.trust.last_act() else {
        panic!("{:?} removes nothing", others.trust.last_act());
    };
    others.trust.removals = vec![OpenRemoval {
        statement: StatementIdentity(*statement.identity().bytes()),
        ..open_removal(removed, Vec::new())
    }];
    others.trust.tell_everything();
    others.steps(2);
}

#[test]
fn a_computer_without_keys_makes_each_group_without_a_relay() {
    let names_the_organization: fn(&mut WorldWithOthers) = |others| {
        others.press("조직 만들기");
        others.world.confirm("플랜드");
        others.press("만들기");
    };
    let makes_the_own_devices: fn(&mut WorldWithOthers) = |others| others.press("내 기기 만들기");
    for (kind, makes) in [
        (GroupKind::Personal, makes_the_own_devices),
        (GroupKind::Organization, names_the_organization),
    ] {
        let mut others = WorldWithOthers::without_a_relay(&[]);
        let made = std::mem::take(&mut others.trust.keys);
        assert_eq!(others.trust.keys, OwnKeys::NotMade);
        others.trust.tell_everything();
        others.steps(2);
        others.open_the_list();
        makes(&mut others);
        others.steps(2);
        let done = ToApp::AnswerToSettingUp(AnswerToSettingUp::Done);
        others.trust.tell(&done);
        others.trust.keys = made;
        others.trust.tell_everything();
        others.act_until_done();
        assert_eq!(others.enclave.questions().len(), 1);
        let own = others.trust.own.id();
        let record = others.trust.record(kind).as_ref().unwrap();
        assert!(record.admits(own, seconds()));
        assert_eq!(others.world.notice(), None);
    }
}

#[test]
fn the_connection_is_set_up_anew_without_a_relay() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    others.open_the_list();
    others.press("연결 설정 새로 하기");
    others.press("새로 하기");
    others.steps(2);
    let asked = FromApp::SetUp(SetUp {
        gives_up_its_groups: true,
    });
    assert_eq!(others.trust.heard, [asked]);
    assert_eq!(others.world.notice(), None);
}

#[test]
fn what_is_taken_away_without_a_relay_is_in_force() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK, LAPTOP]);
    let colleague = founds_an_organization_with_a_colleague(&mut others);
    others.trust.let_in = vec![colleague.id()];
    is_open_to_others(&mut others);
    others.open_the_list();

    others.press("목록에서 빼기");
    others.act_until_done();
    let taken_off = Act::Narrow(Narrowing::TakeOff(colleague.id()));
    assert_eq!(*others.trust.last_act(), taken_off);
    assert!(!others.panel_shows(LET_IN));

    others.press_beside(LAPTOP, "관리");
    others.press("내 기기에서 제거");
    others.press("제거");
    others.act_until_done();
    assert_eq!(*last_body(&others), remove(others.device(LAPTOP)));
    others.open_the_list();
    assert!(!others.panel_shows(LAPTOP));

    others.press("끄기");
    others.act_until_done();
    assert_eq!(*others.trust.last_act(), Act::Narrow(Narrowing::TurnOff));
    assert!(others.panel_shows(IS_OFF));
}

#[test]
fn a_member_leaves_the_organization_without_a_relay_and_is_told_that_nobody_knows() {
    let mut others = WorldWithOthers::without_a_relay(&[]);
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = others.trust.own.clone();
    let founded = record_founded_by(&colleague, (GroupKind::Organization, &[&own]));
    others.trust.organization = Some(founded);
    others.trust.tell_everything();
    others.steps(2);
    others.open_the_list();
    others.press("조직에서 나가기");
    others.press("제거");
    others.act_until_done();
    assert_eq!(*last_body(&others), remove(own.id()));
    assert_eq!(others.enclave.questions().len(), 1);
    let record = others.trust.organization.as_ref().unwrap();
    assert!(!record.admits(own.id(), seconds()));

    the_last_act_waits_as_the_removal_of(own.id(), &mut others);
    assert!(others.panel_shows(REMOVAL_IS_NOT_TOLD));
    assert!(others.panel_shows(NO_RELAY));
    assert_that_nobody_comes_in_an_hour(&mut others);
}

#[test]
fn a_removal_without_a_relay_waits_and_is_told_so() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    let colleague = founds_an_organization_with_a_colleague(&mut others);
    others.open_the_list();
    others.press_beside(OF_A_COLLEAGUE, "관리");
    others.press("조직에서 제거");
    others.press("제거");
    others.act_until_done();
    the_last_act_waits_as_the_removal_of(colleague.id(), &mut others);
    assert_eq!(others.world.notice(), Some(REMOVAL_IS_NOT_TOLD));
    assert_that_nobody_comes_in_an_hour(&mut others);
}

#[test]
fn what_is_signed_for_a_member_without_a_relay_is_in_force_and_told_as_not_known() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    let at_work = others.computer(AT_WORK).device.person.card.clone();
    let members = administers_places_approved(&mut others, &[70]);
    let colleague = members[0].id();
    let record = others.trust.organization.as_mut().unwrap();
    let approval = (record.group(), approve(&at_work));
    let approved = others.trust.own.states(approval, (seconds(), number(202)));
    record.take(vec![approved]);
    others.trust.tell_everything();
    others.steps(2);

    others.open_the_list();
    others.press_beside(WITH_A_PLACE_THAT_ENDS_SOON, "관리");
    others.press("이 컴퓨터 열게 하기");
    others.press("이 컴퓨터 열게 하기");
    others.act_until_done();
    let let_in = Widening::LetIn(colleague);
    let own = others.trust.own.clone();
    assert_eq!(
        *others.trust.last_act(),
        own.widens(let_in, number(others.trust.numbers_given))
    );
    assert_eq!(others.world.notice(), None);

    others.open_the_list();
    others.press("연장");
    others.act_until_done();
    assert_eq!(*last_body(&others), Body::Renew(vec![colleague]));
    assert_eq!(others.world.notice(), Some(CHANGE_IS_NOT_TOLD));

    others.press_beside(WITH_A_PLACE_THAT_ENDS_SOON, "관리");
    others.press("관리자로 지정");
    others.act_until_done();
    assert_eq!(*last_body(&others), Body::MakeAdministrator(colleague));
    assert_eq!(others.world.notice(), Some(CHANGE_IS_NOT_TOLD));
    others.open_the_list();
    assert!(others.panel_shows(CHANGE_IS_NOT_TOLD));
    assert!(!others.panel_shows(NO_RELAY));

    others.names_the_relay(NAME_OF_THE_RELAY);
    assert_eq!(others.world.notice(), None);
    assert!(!others.panel_shows(CHANGE_IS_NOT_TOLD));
}

#[test]
fn a_new_administrator_alone_is_told_as_not_known_without_a_relay_and_with_one_not_at_all() {
    let with_one: fn() -> WorldWithOthers = || WorldWithOthers::of(&[]);
    let without_one: fn() -> WorldWithOthers = || WorldWithOthers::without_a_relay(&[]);
    for (begins, notice) in [(with_one, None), (without_one, Some(CHANGE_IS_NOT_TOLD))] {
        let mut others = begins();
        let colleague = founds_an_organization_with_a_colleague(&mut others);
        others.open_the_list();
        others.press_beside(OF_A_COLLEAGUE, "관리");
        others.press("관리자로 지정");
        others.act_until_done();
        assert_eq!(*last_body(&others), Body::MakeAdministrator(colleague.id()));
        assert_eq!(others.world.notice(), notice);
    }
}

#[test]
fn the_list_holds_the_members_after_the_next_holder_started_without_a_relay() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK, LAPTOP]);
    others.trust.end();
    others.steps(3);
    others.trust.begin();
    others.wait_until("the next holder", |others| others.trust.is_reached());
    others.steps(2);
    others.open_the_list();
    for name in [AT_WORK, LAPTOP] {
        assert!(others.panel_shows(name));
    }
}
