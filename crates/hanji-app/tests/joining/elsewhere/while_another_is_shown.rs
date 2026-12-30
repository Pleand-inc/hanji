#![cfg(test)]

use hanji_protocol::viewer::FromViewer;
use hanji_trust::{Act, ActNumber, Body, GroupKind, Narrowing, Record, Statement, Widening};

use super::clocks_of_a_test::seconds;
use super::device::{Device, GROUP_OF_A_FOUNDING, Person, approve, remove};
use super::pairing::enters_a_code_from;
use super::trusting::{
    IS_OFF, OF_A_COLLEAGUE, founds_an_organization_with_a_colleague, is_open_to_others, last_body,
    number,
};
use super::world_with_others::{AT_WORK, WorldWithOthers, record_founded_by};

const SECONDS_OF_EIGHTY_DAYS: u64 = 80 * 86_400;

struct Given {
    statements: Vec<Statement>,
    count_of_the_wishes: usize,
}

fn is_a_wish_of_the_person(message: &FromViewer) -> bool {
    match message {
        FromViewer::ChangeTabs(_)
        | FromViewer::Start(_)
        | FromViewer::Input(_)
        | FromViewer::OpenQuickTerminal(_)
        | FromViewer::Session(_)
        | FromViewer::Tell(_)
        | FromViewer::SendText(_)
        | FromViewer::StartReport(_) => true,
        FromViewer::Show(_)
        | FromViewer::Looking(_)
        | FromViewer::Size(_)
        | FromViewer::Taken(_)
        | FromViewer::ReadHistory(_)
        | FromViewer::Colours(_) => false,
    }
}

fn given_to_the_shown_one(others: &WorldWithOthers) -> Given {
    let at_work = others.computer(AT_WORK);
    let heard = at_work.holder.heard.iter();
    Given {
        statements: at_work.statements.clone(),
        count_of_the_wishes: heard.filter(|told| is_a_wish_of_the_person(told)).count(),
    }
}

fn shows_another_that_has_the_record(others: &mut WorldWithOthers) -> Given {
    others.attach_to(AT_WORK);
    let count = others.trust.personal.as_ref().unwrap().to_give().len();
    others.wait_until("the statements of the group", |others| {
        others.computer(AT_WORK).statements.len() == count
    });
    given_to_the_shown_one(others)
}

fn nothing_more_was_given(others: &mut WorldWithOthers, before: &Given) {
    others.steps(100);
    let after = given_to_the_shown_one(others);
    assert_eq!(after.statements, before.statements);
    assert_eq!(after.count_of_the_wishes, before.count_of_the_wishes);
    assert!(others.shows(AT_WORK));
    assert!(others.computer(AT_WORK).has_an_open_channel());
}

fn is_signed_by_this_computer(others: &WorldWithOthers, given: u8) {
    let Act::State(statement) = others.trust.last_act() else {
        panic!("{:?} is no statement", others.trust.last_act());
    };
    let own = &others.trust.own.card;
    assert_eq!(statement.signer(), own.identity());
    assert_eq!(statement.number(), number(given));
    assert!(statement.is_signed_by(own.keys().approval()));
}

fn administers_a_place_of_eighty_days(others: &mut WorldWithOthers) -> Device {
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let own = &others.trust.own;
    let at = seconds() - SECONDS_OF_EIGHTY_DAYS;
    let founding = (GROUP_OF_A_FOUNDING, own.founding(GroupKind::Organization));
    let mut record = Record::founded_by(own.states(founding, (at, number(200)))).unwrap();
    let approval = (record.group(), approve(colleague.card()));
    record.take(vec![own.states(approval, (at + 1, number(201)))]);
    others.trust.organization = Some(record);
    others.trust.tell_everything();
    others.steps(2);
    colleague
}

fn manages(others: &mut WorldWithOthers, buttons: &[&str]) {
    others.open_the_list();
    others.press_beside(OF_A_COLLEAGUE, "관리");
    for button in buttons {
        others.press(button);
    }
    others.act_until_done();
}

fn widens(own: &Person, widening: Widening, given: u8) -> Act {
    own.widens(widening, ActNumber::from_bytes([given; 16]))
}

#[test]
fn turning_it_off_closes_this_computer_and_passes_nothing_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    is_open_to_others(&mut others);
    let before = shows_another_that_has_the_record(&mut others);
    others.open_the_list();
    others.press("끄기");
    others.act_until_done();
    assert_eq!(others.trust.acts, [Act::Narrow(Narrowing::TurnOff)]);
    assert!(!others.trust.is_open);
    assert!(others.panel_shows(IS_OFF));
    nothing_more_was_given(&mut others, &before);
}

#[test]
fn each_unsigned_act_goes_to_the_own_holder_and_not_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organization_with_a_colleague(&mut others);
    others.trust.let_in = vec![colleague.id()];
    others.trust.attached = vec![colleague.id()];
    is_open_to_others(&mut others);
    let before = shows_another_that_has_the_record(&mut others);
    others.open_the_list();
    for button in ["연결 끊기", "목록에서 빼기", "끄기"] {
        others.press(button);
        others.act_until_done();
    }
    let acts = [
        Narrowing::EndChannel(colleague.id()),
        Narrowing::TakeOff(colleague.id()),
        Narrowing::TurnOff,
    ]
    .map(Act::Narrow);
    assert_eq!(others.trust.acts, acts);
    nothing_more_was_given(&mut others, &before);
}

#[test]
fn each_signed_act_that_widens_goes_to_the_own_holder_and_not_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = founds_an_organization_with_a_colleague(&mut others);
    let before = shows_another_that_has_the_record(&mut others);
    let own = others.trust.own.clone();
    others.open_the_list();
    others.press("켜기");
    others.act_until_done();
    assert_eq!(*others.trust.last_act(), widens(&own, Widening::TurnOn, 1));
    manages(&mut others, &["이 컴퓨터 열게 하기", "이 컴퓨터 열게 하기"]);
    let lets_in = widens(&own, Widening::LetIn(colleague.id()), 2);
    assert_eq!(*others.trust.last_act(), lets_in);
    nothing_more_was_given(&mut others, &before);
}

#[test]
fn a_joining_goes_to_the_own_holder_and_not_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let before = shows_another_that_has_the_record(&mut others);
    let own = others.trust.own.clone();
    let colleague = Device::named(OF_A_COLLEAGUE, 90);
    let record = record_founded_by(&colleague, (GroupKind::Organization, &[]));
    let mut other = enters_a_code_from(&mut others, (colleague, record));
    other.goes_on_until(&mut others, |_, others| others.panel_shows("참여"));
    others.press("참여");
    other.goes_on_until(&mut others, |other, _| other.has_joined);
    let joins = widens(&own, Widening::Join(other.record.to_bytes()), 1);
    assert_eq!(others.trust.acts, [joins]);
    nothing_more_was_given(&mut others, &before);
}

#[test]
fn each_statement_about_another_group_goes_to_the_own_holder_and_not_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let colleague = administers_a_place_of_eighty_days(&mut others);
    let before = shows_another_that_has_the_record(&mut others);
    let about = colleague.id();

    others.open_the_list();
    others.press("연장");
    others.act_until_done();
    assert_eq!(*last_body(&others), Body::Renew(vec![about]));
    is_signed_by_this_computer(&others, 1);

    manages(&mut others, &["관리자로 지정"]);
    assert_eq!(*last_body(&others), Body::MakeAdministrator(about));
    is_signed_by_this_computer(&others, 2);

    manages(&mut others, &["조직에서 제거", "제거"]);
    assert_eq!(*last_body(&others), remove(about));
    is_signed_by_this_computer(&others, 3);
    nothing_more_was_given(&mut others, &before);
}

#[test]
fn the_founding_of_a_group_goes_to_the_own_holder_and_not_to_the_shown_one() {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    let before = shows_another_that_has_the_record(&mut others);
    others.open_the_list();
    others.press("조직 만들기");
    others.world.confirm("플랜드");
    others.press("만들기");
    others.act_until_done();
    assert!(matches!(last_body(&others), Body::Found(_)));
    is_signed_by_this_computer(&others, 1);
    nothing_more_was_given(&mut others, &before);
}
