#![cfg(test)]

use std::process::Command;
use std::time::{Duration, Instant};

use hanji_channel::{AttemptEnd, EndReason};
use hanji_protocol::trust::AnswerToAnAct;
use hanji_trust::{Act, Card, GroupKind, Narrowing, Record, SECONDS_OF_A_PLACE, Widening};
use tungstenite::http::HeaderValue;

use crate::certificates::certificates_in;
use crate::device::{Device, approve, remove};
use crate::kept_channel::{
    acknowledges_everything, are_attached_now, is_answered, waits_for_the_attached,
};
use crate::relay_of_a_test::{Guest, RelayOfATest};
use crate::shared_terminal::SharedTerminal;
use crate::visit::{Visit, asks};
use crate::visited::{InAnOrganisation, Visited};
use crate::world::{World, seconds};

const LONGEST_END: Duration = Duration::from_secs(1);
const SECONDS_THAT_ARE_LEFT: u64 = 40;
const SECONDS_OF_A_DAY: u64 = 86_400;

struct Typing {
    terminal: SharedTerminal,
    visit: Visit,
    relay: Guest,
}

impl Typing {
    fn into_a_terminal_of(world: &World, (mut visit, mut relay): (Visit, Guest)) -> Self {
        visit.is_greeted(&mut relay);
        let mut terminal = SharedTerminal::in_the(world);
        terminal.reads(&mut visit, (&relay, "before"));
        is_answered(&mut visit, &mut relay);
        acknowledges_everything(&mut visit, &relay);
        Self {
            terminal,
            visit,
            relay,
        }
    }

    fn ends_with(&mut self, reason: EndReason, began: Instant) {
        self.terminal
            .is_typed_into(&mut self.visit, (&self.relay, "too late"));
        assert_eq!(self.visit.end(&mut self.relay), reason);
        assert!(began.elapsed() < LONGEST_END);
        self.terminal.goes_on_after_reading_only(&["before"]);
    }
}

fn organisation_of(cards: &[(&Card, u64)]) -> (Device, Record) {
    let administrator = Device::named("관리자 맥", 100);
    let mut record = administrator.founds(GroupKind::Organisation, cards[0].1);
    for (card, approved_at) in cards {
        let approval = (approve(card), *approved_at);
        record.take(vec![
            administrator.states_elsewhere(record.group(), approval),
        ]);
    }
    (administrator, record)
}

fn joined_with_a_place_since(
    approved_at: u64,
    (world, jisu): (World, &Device),
) -> InAnOrganisation {
    let mut app = world.app();
    let person = app.sets_up();
    let (administrator, record) =
        organisation_of(&[(jisu.card(), approved_at), (&person.card, seconds())]);
    let joining = Widening::Join(record.to_bytes());
    assert_eq!(app.widens(&person, joining), AnswerToAnAct::Accepted);
    InAnOrganisation {
        world,
        app,
        person,
        administrator,
        record,
    }
}

fn is_let_in_and_types(joined: &mut InAnOrganisation, jisu: &Device) -> Typing {
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(
        joined.app.widens(&joined.person, lets_in),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    let group = joined.record.group();
    let mut relay = joined.world.relay.takes(group, joined.person.id());
    let visit = asks(jisu, (group, &joined.person.card), &mut relay).opened();
    Typing::into_a_terminal_of(&joined.world, (visit, relay))
}

fn refusal_of(
    (joined, jisu): (&InAnOrganisation, &Device),
    relay: &mut Guest,
) -> Option<AttemptEnd> {
    let way = (joined.record.group(), &joined.person.card);
    asks(jisu, way, relay).refusal()
}

fn date_in_days(days: u32) -> HeaderValue {
    let told = Command::new("/bin/date")
        .env("LC_ALL", "C")
        .args(["-u", &format!("-v+{days}d"), "+%a, %d %b %Y %H:%M:%S GMT"])
        .output()
        .unwrap();
    String::from_utf8(told.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

#[test]
fn a_place_goes_on_by_the_clock_of_the_computer_when_the_relay_names_a_time_after_its_end() {
    let jisu = Device::named("지수의 맥", 178);
    let mut world = World::planned("another-time");
    let certificates = certificates_in(&world.base.join("of-another-time"));
    world.is_reached_through(RelayOfATest::that_names_the_time(
        certificates,
        Some(date_in_days(100)),
    ));
    world.start();
    let approved_at = seconds() - 10 * SECONDS_OF_A_DAY;
    let mut joined = joined_with_a_place_since(approved_at, (world, &jisu));
    is_let_in_and_types(&mut joined, &jisu);
}

#[test]
fn turning_it_off_ends_the_channel_within_a_second_and_the_terminal_goes_on() {
    let laptop = Device::named("집 맥북", 170);
    let mut visited = Visited::by_the_personal_group_of("off-while-typing", &[&laptop]);
    let visit = visited.is_asked_by(&laptop).opened();
    let mut typing = Typing::into_a_terminal_of(&visited.world, (visit, visited.relay));
    let began = Instant::now();
    assert_eq!(
        visited.app.does(&Act::Narrow(Narrowing::TurnOff)),
        AnswerToAnAct::Accepted
    );
    typing.ends_with(EndReason::TurnedOff, began);
}

#[test]
fn a_removal_ends_the_channel_within_a_second_and_the_terminal_goes_on() {
    let jisu = Device::named("지수의 맥", 171);
    let mut joined = InAnOrganisation::with("removed-while-typing", &[&jisu]);
    let mut typing = is_let_in_and_types(&mut joined, &jisu);
    let removal = joined
        .administrator
        .states_elsewhere(joined.record.group(), (remove(jisu.id()), seconds()));
    let began = Instant::now();
    typing.relay.gives(&[removal]);
    typing.ends_with(EndReason::NotAMember, began);
    assert_eq!(
        refusal_of((&joined, &jisu), &mut typing.relay),
        Some(AttemptEnd::NotAMember)
    );
}

#[test]
fn the_end_of_the_ninety_days_ends_the_channel_within_a_second_and_the_terminal_goes_on() {
    let jisu = Device::named("지수의 맥", 172);
    let approved_at = seconds() - SECONDS_OF_A_PLACE + SECONDS_THAT_ARE_LEFT;
    let world = World::named("ninety-days");
    let mut joined = joined_with_a_place_since(approved_at, (world, &jisu));
    let mut typing = is_let_in_and_types(&mut joined, &jisu);
    let began = Instant::now();
    joined
        .world
        .time_passes(Duration::from_secs(SECONDS_THAT_ARE_LEFT));
    typing.ends_with(EndReason::NotAMember, began);
    assert_eq!(
        refusal_of((&joined, &jisu), &mut typing.relay),
        Some(AttemptEnd::NotAMember)
    );
}

#[test]
fn taking_it_off_the_list_ends_the_channel_within_a_second_and_the_terminal_goes_on() {
    let jisu = Device::named("지수의 맥", 173);
    let mut joined = InAnOrganisation::with("off-the-list-while-typing", &[&jisu]);
    let mut typing = is_let_in_and_types(&mut joined, &jisu);
    let began = Instant::now();
    let takes_off = Act::Narrow(Narrowing::TakeOff(jisu.id()));
    assert_eq!(joined.app.does(&takes_off), AnswerToAnAct::Accepted);
    typing.ends_with(EndReason::TakenOffTheList, began);
    assert_eq!(
        refusal_of((&joined, &jisu), &mut typing.relay),
        Some(AttemptEnd::NotLetIn)
    );
}

#[test]
fn a_device_that_is_taken_off_the_list_keeps_its_channel_through_the_personal_group() {
    let laptop = Device::named("집 맥북", 174);
    let mut visited = Visited::by_the_personal_group_of("another-way", &[&laptop]);
    let approvals = [
        (laptop.card(), seconds()),
        (&visited.person.card, seconds()),
    ];
    let (_, record) = organisation_of(&approvals);
    let group = record.group();
    for widening in [
        Widening::Join(record.to_bytes()),
        Widening::LetIn(laptop.id()),
    ] {
        assert_eq!(
            visited.app.widens(&visited.person, widening),
            AnswerToAnAct::Accepted
        );
    }
    let _of_the_organisation = visited.world.relay.takes(group, visited.person.id());
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    let takes_off = Act::Narrow(Narrowing::TakeOff(laptop.id()));
    assert_eq!(visited.app.does(&takes_off), AnswerToAnAct::Accepted);
    visited.app.waits_for("an empty list", |told| {
        told.let_in.as_ref().is_some_and(Vec::is_empty)
    });
    is_answered(&mut visit, &mut visited.relay);
    are_attached_now(&mut visited.app, &[&laptop]);
}

#[test]
fn a_device_that_is_cut_off_while_it_types_ends_within_a_second_and_the_other_one_types_on() {
    let (laptop, jisu) = (
        Device::named("집 맥북", 175),
        Device::named("지수의 맥", 176),
    );
    let mut visited = Visited::by_the_personal_group_of("cut-off-while-typing", &[&laptop, &jisu]);
    let mut of_jisu = visited.is_asked_by(&jisu).opened();
    of_jisu.is_greeted(&mut visited.relay);
    let visit = visited.is_asked_by(&laptop).opened();
    let mut typing = Typing::into_a_terminal_of(&visited.world, (visit, visited.relay));
    let began = Instant::now();
    let ends = Act::Narrow(Narrowing::EndChannel(laptop.id()));
    assert_eq!(visited.app.does(&ends), AnswerToAnAct::Accepted);
    typing.ends_with(EndReason::EndedAtTheComputer, began);
    typing
        .terminal
        .reads(&mut of_jisu, (&typing.relay, "of the other"));
    is_answered(&mut of_jisu, &mut typing.relay);
}

#[test]
fn a_second_channel_of_an_attached_device_is_judged_by_the_list_of_its_own_moment() {
    let jisu = Device::named("지수의 맥", 177);
    let mut joined = InAnOrganisation::with("second-channel", &[&jisu]);
    let mut typing = is_let_in_and_types(&mut joined, &jisu);
    let way = (joined.record.group(), &joined.person.card);
    let mut second = asks(&jisu, way, &mut typing.relay).opened();
    second.is_greeted(&mut typing.relay);
    is_answered(&mut typing.visit, &mut typing.relay);
    let takes_off = Act::Narrow(Narrowing::TakeOff(jisu.id()));
    assert_eq!(joined.app.does(&takes_off), AnswerToAnAct::Accepted);
    for visit in [&mut typing.visit, &mut second] {
        assert_eq!(visit.end(&mut typing.relay), EndReason::TakenOffTheList);
    }
    assert_eq!(
        refusal_of((&joined, &jisu), &mut typing.relay),
        Some(AttemptEnd::NotLetIn)
    );
}
