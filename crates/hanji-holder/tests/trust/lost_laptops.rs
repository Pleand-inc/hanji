#![cfg(test)]

use std::fs;

use hanji_protocol::trust::{AnswerToAnAct, AnswerToSettingUp};
use hanji_trust::GroupKind;

use crate::desk::{Desk, opening};
use crate::device::{Device, approve, remove};
use crate::visit::asks;
use crate::visited::Visited;
use crate::world::{seconds, wait_until};

#[test]
fn a_computer_that_the_lost_laptop_removed_keeps_its_terminals_and_opens_to_a_new_laptop() {
    let (lost, new) = (Device::named("잃은 맥", 188), Device::named("새 맥북", 189));
    let Visited {
        world,
        mut app,
        person,
        group,
        mut relay,
    } = Visited::by_the_personal_group_of("removed-by-the-lost", &[&lost]);
    let mut here = Desk::at_the_computer(&world);
    let read = world.base.join("read");
    let agent = here
        .opens(opening(&format!(
            "echo before the loss; exec tee '{}'",
            read.display()
        )))
        .agent;
    here.looks_at(&[agent]);
    here.until_it_shows(agent, "before the loss");
    let tab = here.tab_with(agent);

    let removal = (remove(person.id()), seconds());
    relay.gives(&[lost.states_elsewhere(group, removal)]);
    assert!(relay.is_gone());
    app.waits_for_the_record(GroupKind::Personal, |record| {
        record.removal_of(person.id()).is_some()
    });

    assert_eq!(app.asks_to_set_up(true), AnswerToSettingUp::Done);
    app.waits_for("other keys and no group", |told| {
        told.records.values().all(Vec::is_empty)
    });
    let anew = app.person_of_the_computer();
    assert_ne!(anew.id(), person.id());
    let new_group = app.founds(&anew, GroupKind::Personal);
    assert_ne!(new_group, group);
    let approval = (new_group, approve(new.card()));
    assert_eq!(app.states(&anew, approval), AnswerToAnAct::Accepted);
    app.turns_it_on(&anew);

    let mut relay = world.relay.takes(new_group, anew.id());
    for (of, card) in [(new_group, &anew.card), (group, &person.card)] {
        let refusal = asks(&lost, (of, card), &mut relay).refusal();
        assert_eq!(refusal, None);
    }
    let visit = asks(&new, (new_group, &anew.card), &mut relay).opened();
    let mut elsewhere = Desk::elsewhere(visit, relay);
    assert_eq!(elsewhere.tab_with(agent), tab);
    elsewhere.looks_at(&[agent]);
    elsewhere.until_it_shows(agent, "before the loss");
    elsewhere.types(agent, "typed at the new laptop\n");
    wait_until("the program of before", || {
        fs::read_to_string(&read).is_ok_and(|text| text == "typed at the new laptop\n")
    });
    here.until_it_shows(agent, "typed at the new laptop");
}
