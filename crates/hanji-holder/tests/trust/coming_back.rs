#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::time::{Duration, Instant};

use hanji_channel::EndReason;
use hanji_protocol::closing::Reason;
use hanji_protocol::purpose::Purpose;

use crate::desk::{Desk, opening};
use crate::device::Device;
use crate::visit::asks;
use crate::visited::Visited;
use crate::window::Window;
use crate::world::wait_until;

const LINES_DURING_THE_CUT: usize = 10_000;
const KEYS_BEFORE_THE_HANDOVER: u64 = 50;
const KEYS_AFTER_IT: u64 = 50;
const MOST_KEYS: u64 = 10_000;
const LONGEST_WAY_BACK: Duration = Duration::from_secs(5);

fn numbered(from: usize) -> Vec<String> {
    (from..LINES_DURING_THE_CUT)
        .map(|number| format!("line {number}."))
        .collect()
}

#[test]
fn what_a_program_printed_during_a_cut_is_shown_and_can_be_read_after_it() {
    let laptop = Device::named("집 맥북", 182);
    let mut visited = Visited::by_the_personal_group_of("printed-in-a-cut", &[&laptop]);
    let visit = visited.is_asked_by(&laptop).opened();
    let Visited {
        world,
        mut app,
        person,
        group,
        relay,
    } = visited;
    let mut here = Desk::at_the_computer(&world);
    let mut before = Desk::elsewhere(visit, relay);
    let is_cut = world.base.join("is-cut");
    let agent = before
        .opens(opening(&format!(
            "echo ready; until [ -e '{}' ]; do sleep 0.02; done
             awk 'BEGIN {{ for (n = 0; n < {LINES_DURING_THE_CUT}; n++) print \"line \" n \".\" }}'
             echo the end; exec cat",
            is_cut.display()
        )))
        .agent;
    here.looks_at(&[agent]);
    before.looks_at(&[agent]);
    here.until_it_shows(agent, "ready");
    before.until_it_shows(agent, "ready");

    before
        .line
        .relay
        .closes_with("the relay is replaced by a new version");
    app.waits_for("a device that is gone", |told| {
        told.attached.as_ref().is_some_and(Vec::is_empty)
    });
    fs::write(&is_cut, "").unwrap();
    here.until_it_shows(agent, "the end");

    let mut relay = world.relay.takes(group, person.id());
    let visit = asks(&laptop, (group, &person.card), &mut relay).opened();
    let mut after = Desk::elsewhere(visit, relay);
    after.looks_at(&[agent]);
    after.until_it_shows(agent, "the end");
    assert_eq!(after.shown[&agent], here.shown[&agent]);

    let above = after.rows_above_the_screen(agent);
    assert_eq!(above, here.rows_above_the_screen(agent));
    let shows = &after.shown[&agent];
    let kept = usize::try_from(shows.first_row - shows.oldest_row).unwrap();
    assert_eq!(above.len(), kept);
    let lines = above
        .into_iter()
        .chain(shows.rows.clone())
        .filter(|row| row.starts_with("line "))
        .collect::<Vec<_>>();
    assert!(lines.len() > shows.rows.len());
    assert_eq!(lines, numbered(LINES_DURING_THE_CUT - lines.len()));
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
