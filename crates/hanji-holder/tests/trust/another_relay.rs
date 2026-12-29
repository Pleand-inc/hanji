#![cfg(test)]

use std::time::{Duration, Instant};

use hanji_protocol::trust::{AnswerToAnAct, StandingOfARelay};
use hanji_trust::{Body, DeviceId, GroupId, GroupKind, Statement};

use crate::app::App;
use crate::device::{Device, approve, remove};
use crate::kept_channel::{is_answered, waits_for_the_attached};
use crate::plan::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY};
use crate::relay_of_a_test::RelayOfATest;
use crate::relays::{
    LESS_THAN_THE_WAIT_THAT_IS_LEFT, LONG_ENOUGH_FOR_AN_ATTEMPT,
    computer_that_waits_for_its_next_attempt, waits_for_the_relay,
};
use crate::shared_terminal::SharedTerminal;
use crate::visited::Visited;
use crate::world::World;

const NOT_ADMITTED: &str = "group not admitted";
const LONGEST_END: Duration = Duration::from_secs(1);
const LONGEST_TIME_UNTIL_A_DEVICE_IS_GONE: Duration = Duration::from_secs(2);
const LONGER_THAN_THE_FIRST_WAIT: Duration = Duration::from_secs(5);

struct ClosedComputer {
    world: World,
    app: App,
    own: (GroupId, DeviceId),
}

fn is_the_removal_of(device: &Device) -> impl Fn(&Statement) -> bool {
    |statement| *statement.body() == remove(device.id())
}

impl ClosedComputer {
    fn that_removed(name: &str, lost: &[&Device]) -> Self {
        let world = World::named(name);
        let mut app = world.app();
        let person = app.sets_up();
        let group = app.founds(&person, GroupKind::Personal);
        let approvals = lost.iter().map(|device| approve(device.card()));
        let removals = lost.iter().map(|device| remove(device.id()));
        for body in approvals.chain(removals).collect::<Vec<Body>>() {
            assert_eq!(app.states(&person, (group, body)), AnswerToAnAct::Accepted);
        }
        let own = (group, person.id());
        let mut computer = Self { world, app, own };
        computer.hands_over_to(|world| &world.relay, lost);
        computer
    }

    fn hands_over_to(&mut self, which: fn(&World) -> &RelayOfATest, lost: &[&Device]) {
        let (group, own) = self.own;
        let mut guest = which(&self.world).takes(group, own);
        let given = guest.statements_until_it_is_gone();
        for device in lost {
            assert!(given.iter().any(is_the_removal_of(device)));
        }
        self.app.waits_for("removals that the relay has", |told| {
            told.removals.as_ref().is_some_and(Vec::is_empty)
        });
    }

    fn waits_for_a_removal_that_the_relay_lacks(&mut self) {
        self.app
            .waits_for("a removal that the relay lacks", |told| {
                told.removals
                    .as_ref()
                    .is_some_and(|open| open.iter().any(|removal| !removal.is_at_the_relay))
            });
    }
}

#[test]
fn another_relay_takes_the_place_of_the_one_before_within_a_second() {
    let laptop = Device::named("집 맥북", 230);
    let mut visited = Visited::by_the_personal_group_of("goes-over", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    let mut terminal = SharedTerminal::in_the(&visited.world);
    terminal.reads(&mut visit, (&visited.relay, "before"));
    waits_for_the_attached(&mut visited.app, &[&laptop]);
    let began = Instant::now();
    visited.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    assert!(visited.relay.is_gone());
    let guest = visited.world.other_relay.next_guest();
    assert!(began.elapsed() < LONGEST_END, "{:?}", began.elapsed());
    waits_for_the_attached(&mut visited.app, &[]);
    assert!(began.elapsed() < LONGEST_TIME_UNTIL_A_DEVICE_IS_GONE);
    guest.proves_itself(visited.group, visited.person.id());
    guest.is_taken_with(&[]);
    visited.relay = guest;
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    terminal.reads(&mut visit, (&visited.relay, "after"));
    let relay = &visited.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn no_relay_ends_the_connection_within_a_second_and_begins_none() {
    let laptop = Device::named("집 맥북", 231);
    let mut visited = Visited::by_the_personal_group_of("goes-off", &[&laptop]);
    visited.is_asked_by(&laptop).opened();
    waits_for_the_attached(&mut visited.app, &[]);
    let began = Instant::now();
    visited.app.names_no_relay();
    assert!(visited.relay.is_gone());
    assert!(began.elapsed() < LONGEST_END, "{:?}", began.elapsed());
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::NotWanted);
    let relay = &visited.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn the_same_relay_in_other_letters_keeps_the_channel() {
    let laptop = Device::named("집 맥북", 232);
    let mut visited = Visited::by_the_personal_group_of("same-relay", &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    for name in [NAME_OF_THE_RELAY, "wss://Relay.example.org"] {
        visited.app.names_the_relay(name);
        visited.app.is_answered();
        is_answered(&mut visit, &mut visited.relay);
    }
    let relay = &visited.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn a_computer_that_wants_no_connection_begins_none_at_another_relay() {
    let mut world = World::named("wants-none");
    let mut app = world.app();
    let person = app.sets_up();
    app.founds(&person, GroupKind::Personal);
    app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    app.is_answered();
    world.time_passes(Duration::from_hours(1));
    for relay in [&world.relay, &world.other_relay] {
        assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    }
}

#[test]
fn a_failed_attempt_at_another_relay_is_followed_by_the_first_wait() {
    let (world, mut app) = computer_that_waits_for_its_next_attempt("waits-set-back");
    app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let other = &world.other_relay;
    assert!(!other.has_no_guest_within(LESS_THAN_THE_WAIT_THAT_IS_LEFT));
    assert!(!other.has_no_guest_within(LONGER_THAN_THE_FIRST_WAIT));
}

#[test]
fn the_refusal_of_a_relay_is_forgotten_with_it() {
    let mut visited = Visited::by_the_personal_group_of("refusal-forgotten", &[]);
    let refused = StandingOfARelay::Refused(NOT_ADMITTED.to_owned());
    let own = visited.person.id();
    visited.relay.closes_with(NOT_ADMITTED);
    waits_for_the_relay(&mut visited.app, &refused);
    visited.app.names_no_relay();
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::NotWanted);
    visited.app.names_the_relay(NAME_OF_THE_RELAY);
    let again = visited.world.relay.takes(visited.group, own);
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Connected);
    again.closes_with(NOT_ADMITTED);
    waits_for_the_relay(&mut visited.app, &refused);
    visited.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let _other = visited.world.other_relay.takes(visited.group, own);
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Connected);
}

#[test]
fn the_refusal_of_another_relay_is_told_and_the_one_before_is_not_asked() {
    let mut visited = Visited::by_the_personal_group_of("refused-by-the-other", &[]);
    visited.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    visited
        .world
        .other_relay
        .next_guest()
        .closes_with(NOT_ADMITTED);
    let refused = StandingOfARelay::Refused(NOT_ADMITTED.to_owned());
    waits_for_the_relay(&mut visited.app, &refused);
    let relay = &visited.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn a_place_that_a_relay_gave_to_another_connection_is_asked_for_at_the_next_one() {
    let mut visited = Visited::by_the_personal_group_of("replaced-forgotten", &[]);
    visited.relay.closes_with("replaced");
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Replaced);
    visited.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let own = visited.person.id();
    let _other = visited.world.other_relay.takes(visited.group, own);
    waits_for_the_relay(&mut visited.app, &StandingOfARelay::Connected);
}

#[test]
fn each_removal_goes_to_another_relay_also_from_a_closed_computer() {
    let (first, second) = (Device::named("잃은 맥", 233), Device::named("둘째 맥", 234));
    let lost = [&first, &second];
    let mut computer = ClosedComputer::that_removed("removals-go-over", &lost);
    computer.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    computer.waits_for_a_removal_that_the_relay_lacks();
    computer.hands_over_to(|world| &world.other_relay, &lost);
    computer.world.start_again();
    let other = &computer.world.other_relay;
    assert!(other.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
}

#[test]
fn a_removal_that_a_relay_took_waits_for_the_next_one_without_a_connection_in_between() {
    let lost = Device::named("잃은 맥", 235);
    let mut computer = ClosedComputer::that_removed("none-in-between", &[&lost]);
    computer.app.names_no_relay();
    computer.app.is_answered();
    assert_eq!(computer.app.told.removals, Some(Vec::new()));
    let relay = &computer.world.relay;
    assert!(relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    computer.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    computer.hands_over_to(|world| &world.other_relay, &[&lost]);
}

#[test]
fn a_removal_is_told_as_unknown_until_another_relay_that_was_silent_answers() {
    let lost = Device::named("잃은 맥", 236);
    let mut computer = ClosedComputer::that_removed("silent-other", &[&lost]);
    computer.app.names_the_relay(NAME_OF_THE_OTHER_RELAY);
    let silent = computer.world.other_relay.next_guest();
    computer.waits_for_a_removal_that_the_relay_lacks();
    drop(silent);
    computer.world.time_passes(Duration::from_mins(10));
    computer.waits_for_a_removal_that_the_relay_lacks();
    computer.hands_over_to(|world| &world.other_relay, &[&lost]);
}
