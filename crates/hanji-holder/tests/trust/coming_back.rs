#![cfg(test)]

use std::fs;

use crate::desk::{Desk, opening};
use crate::device::Device;
use crate::visit::asks;
use crate::visited::Visited;

const LINES_DURING_THE_CUT: usize = 10_000;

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
