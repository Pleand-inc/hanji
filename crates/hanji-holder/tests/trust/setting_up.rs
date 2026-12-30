#![cfg(test)]

use std::fs;
#[cfg(unix)]
use std::path::Path;
use std::time::Duration;

use hanji_protocol::trust::{AnswerToAnAct, AnswerToSettingUp, OwnKeys};
use hanji_trust::{GroupKind, Widening};

use crate::device::Device;
use crate::trusted::trusted_by_the_holder_of;
use crate::visited::InAnOrganisation;
use crate::window::Window;
use crate::world::World;

const NO_SECURE_ENCLAVE: &str = "11";
const NOT_RESTORED: &str = "13";
const LONG_ENOUGH_FOR_AN_ATTEMPT: Duration = Duration::from_secs(3);

#[cfg(unix)]
fn mode_of(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn a_terminal_works_in(world: &World) {
    fs::write(world.base.join(".zshrc"), "").unwrap();
    let mut window = Window::attached_to(world);
    let terminal = window.opens_lines("echo ready; exec cat");
    window.shows(terminal);
    window.until_it_shows(terminal, "ready");
    window.types(terminal, "typed at the computer\n");
    window.until_it_shows(terminal, "typed at the computer");
}

#[test]
fn a_computer_has_no_keys_until_its_person_sets_up_remote_access_and_keeps_them_then() {
    let mut world = World::named("set-up");
    let mut app = world.app();
    app.waits_for("the own keys", |told| told.keys.is_some());
    assert_eq!(app.told.keys, Some(OwnKeys::NotMade));
    let person = app.sets_up();
    #[cfg(unix)]
    assert_eq!(mode_of(&world.file_of_the_trust("keys")), 0o600);
    world.start_again();
    assert_eq!(world.app().person_of_the_computer().id(), person.id());
}

#[test]
fn a_computer_without_a_secure_enclave_gets_no_keys() {
    let world = World::planned("no-enclave");
    world.enclave.ends_with(NO_SECURE_ENCLAVE);
    let mut world = world;
    world.start();
    let mut app = world.app();
    assert_eq!(
        app.asks_to_set_up(false),
        AnswerToSettingUp::NoSecureEnclave
    );
    assert_eq!(app.told.keys, Some(OwnKeys::NotMade));
    assert!(!world.file_of_the_trust("keys").exists());
    a_terminal_works_in(&world);
}

#[test]
fn keys_that_the_enclave_does_not_restore_are_of_another_computer_and_open_nothing() {
    let mut world = World::named("copied");
    let mut app = world.app();
    let person = app.sets_up();
    let group = app.founds(&person, GroupKind::Personal);
    app.turns_it_on(&person);
    let _relay = world.relay.takes(group, person.id());
    world.enclave.ends_with(NOT_RESTORED);
    world.start_again();
    let mut app = world.app();
    app.waits_for("keys of another computer", |told| {
        told.keys == Some(OwnKeys::OfAnotherComputer)
    });
    assert!(app.record(GroupKind::Personal).is_none());
    assert!(world.relay.has_no_guest_within(LONG_ENOUGH_FOR_AN_ATTEMPT));
    a_terminal_works_in(&world);
}

#[test]
fn a_member_of_both_groups_keeps_its_keys_and_places_until_its_person_gives_them_up() {
    let mut joined = InAnOrganisation::with("both-groups", &[]);
    joined.app.founds(&joined.person, GroupKind::Personal);
    let before = trusted_by_the_holder_of(&joined.world);
    assert!(before.records.values().all(|record| !record.is_empty()));
    assert_eq!(
        joined.app.asks_to_set_up(false),
        AnswerToSettingUp::WouldLeaveItsGroups
    );
    let person = joined.world.app().person_of_the_computer();
    assert_eq!(person.id(), joined.person.id());
    assert_eq!(trusted_by_the_holder_of(&joined.world), before);
}

#[test]
fn a_computer_with_new_keys_is_in_no_group_and_closed_and_its_list_is_empty() {
    let jisu = Device::named("지수의 맥", 170);
    let mut joined = InAnOrganisation::with("emptied", &[&jisu]);
    let lets_in = Widening::LetIn(jisu.id());
    assert_eq!(
        joined.app.widens(&joined.person, lets_in),
        AnswerToAnAct::Accepted
    );
    joined.app.turns_it_on(&joined.person);
    let before = trusted_by_the_holder_of(&joined.world);
    assert_eq!(before.is_open, Some(true));
    assert_eq!(before.let_in.map(|devices| devices.len()), Some(1));
    assert_eq!(joined.app.asks_to_set_up(true), AnswerToSettingUp::Done);
    let person = joined.world.app().person_of_the_computer();
    assert_ne!(person.id(), joined.person.id());
    let after = trusted_by_the_holder_of(&joined.world);
    assert!(after.records.values().all(Vec::is_empty));
    assert_eq!(after.let_in, Some(Vec::new()));
    assert_eq!(after.is_open, Some(false));
}

#[test]
fn keys_are_made_anew_only_when_the_person_gives_the_groups_up() {
    let world = World::named("anew");
    let mut app = world.app();
    let before = app.sets_up();
    app.founds(&before, GroupKind::Personal);
    assert_eq!(
        app.asks_to_set_up(false),
        AnswerToSettingUp::WouldLeaveItsGroups
    );
    assert_eq!(app.person_of_the_computer().id(), before.id());
    assert_eq!(app.asks_to_set_up(true), AnswerToSettingUp::Done);
    app.waits_for("other keys and no group", |told| {
        told.records.values().all(Vec::is_empty)
    });
    assert_ne!(app.person_of_the_computer().id(), before.id());
}
