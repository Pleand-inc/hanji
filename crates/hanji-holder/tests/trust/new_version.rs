#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::time::{Duration, Instant};

use hanji_channel::EndReason;
use hanji_protocol::closing::Reason;
use hanji_protocol::purpose::Purpose;
use hanji_protocol::trust::{ActRefusal, AnswerToAnAct};
use hanji_trust::Widening;

use crate::desk::{Desk, opening};
use crate::device::Device;
use crate::named_relays::OpenComputer;
use crate::plan::RELAY_FINDS_NO_ROOM;
use crate::trusted::trusted_by_the_holder_of;
use crate::visit::asks;
use crate::visited::Visited;
use crate::window::Window;
use crate::world::{World, wait_until};

const KEYS_BEFORE_THE_HANDOVER: u64 = 50;
const KEYS_AFTER_IT: u64 = 50;
const MOST_KEYS: u64 = 10_000;
const LONGEST_WAY_BACK: Duration = Duration::from_secs(5);

fn a_new_version_takes_over(world: &World) {
    world.a_new_version_lies_ready();
    Window::that_begins_with(world, Purpose::TakeOver).until_it_is_closed();
    wait_until("a new version that took over", || {
        world.text_of_the_log().contains("\"took-over\"")
    });
}

#[test]
fn a_number_from_before_a_handover_is_refused_after_it_and_changes_nothing() {
    let mut world = World::named("number-handed-over");
    let mut app = world.app();
    let person = app.sets_up();
    let before = trusted_by_the_holder_of(&world);
    let turns_on = person.widens(Widening::TurnOn, app.number());
    world.time_passes(Duration::from_secs(5));
    a_new_version_takes_over(&world);
    assert_eq!(
        world.app().does(&turns_on),
        AnswerToAnAct::Refused(ActRefusal::NumberNotValid)
    );
    assert_eq!(trusted_by_the_holder_of(&world), before);
}

#[test]
fn a_new_version_that_takes_over_uses_the_relay_without_being_told() {
    let computer = OpenComputer::that_uses_the_relay("relay-over-a-handover");
    a_new_version_takes_over(&computer.world);
    computer.uses_the_relay_and_no_other();
}

#[test]
fn a_new_version_uses_a_relay_that_was_not_written_until_it_ends() {
    let computer = OpenComputer::that_uses_the_relay("unwritten-over-a-handover");
    computer.world.holds(RELAY_FINDS_NO_ROOM);
    computer.goes_over_to_the_other_relay();
    a_new_version_takes_over(&computer.world);
    computer.uses_the_relay_and_no_other();
    computer.goes_over_to_the_other_relay();
}

#[test]
fn a_device_that_types_is_attached_to_a_new_version_within_five_seconds_and_no_key_is_lost() {
    let laptop = Device::named("집 맥북", 183);
    let mut visited = Visited::by_the_personal_group_of("typed-in-a-handover", &[&laptop]);
    let visit = visited.is_asked_by(&laptop).opened();
    let Visited {
        world,
        app: _app,
        person,
        group,
        relay,
    } = visited;
    let mut before = Desk::elsewhere(visit, relay);
    let typed = world.base.join("typed");
    let agent = before
        .opens(opening(&format!(
            "stty raw -echo; echo ready; exec cat > '{}'",
            typed.display()
        )))
        .agent;
    before.looks_at(&[agent]);
    before.until_it_shows(agent, "ready");

    world.a_new_version_lies_ready();
    let mut messages_until = BTreeMap::new();
    let mut last_key = 0;
    let mut asker = None;
    while before.closing.is_none() {
        last_key += 1;
        before.types(agent, &format!("{last_key}\n"));
        messages_until.insert(last_key, before.count_of_the_sent);
        if last_key == KEYS_BEFORE_THE_HANDOVER {
            asker = Some(Window::that_begins_with(&world, Purpose::TakeOver));
        }
        before.goes_on();
        assert!(last_key < MOST_KEYS, "the holder was not handed over");
    }
    let closing = before.closing.clone().unwrap();
    assert_eq!(closing.reason, Reason::HandedOver);
    let ended = before.line.visit.end(&mut before.line.relay);
    let gone = Instant::now();
    assert_eq!(ended, EndReason::HandedOver);

    let mut relay = world.relay.takes(group, person.id());
    let visit = asks(&laptop, (group, &person.card), &mut relay).opened();
    let mut after = Desk::elsewhere(visit, relay);
    assert!(gone.elapsed() < LONGEST_WAY_BACK, "{:?}", gone.elapsed());
    asker.unwrap().until_it_is_closed();
    wait_until("a new version that took over", || {
        world.text_of_the_log().contains("\"took-over\"")
    });

    let keys = last_key + KEYS_AFTER_IT;
    let not_handled = |key: &u64| {
        messages_until
            .get(key)
            .is_none_or(|sent| *sent > closing.handled_messages)
    };
    for key in (1..=keys).filter(not_handled) {
        after.types(agent, &format!("{key}\n"));
    }
    wait_until("the last key", || {
        after.goes_on();
        fs::read_to_string(&typed).is_ok_and(|text| text.ends_with(&format!("\n{keys}\n")))
    });
    let expected = (1..=keys)
        .map(|key| key.to_string() + "\n")
        .collect::<String>();
    assert_eq!(fs::read_to_string(&typed).unwrap(), expected);
}
