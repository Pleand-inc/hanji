#![cfg(test)]

use std::fs;

use hanji_app::configuration::copy::KeptCopy;
use hanji_protocol::closing::Reason;
use hanji_protocol::relay::RelayHost;
use hanji_protocol::versions::{SPOKEN, Versions};

use super::named_relays::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY};
use super::world_with_others::{AT_WORK, OF_THIS_COMPUTER, WorldWithOthers};
use crate::holder_of_a_test::HolderOfATest;
use crate::world::tabs;

pub(super) const NAMES_THE_RELAY: &str = "set relay relay.example.org";
const NAMES_THE_OTHER_RELAY_IN_SCHEME: &str = r#"(set-options! :relay "other.example.org")"#;
const DOES_NOT_WORK: &str = "(set-options! :font-size 15";
const OLDER: &str = "0.3.0";
const OF_THE_VERSION_BEFORE: Versions = Versions {
    lowest: 2,
    highest: 3,
};

fn named(name: &str) -> Option<RelayHost> {
    let host = RelayHost::named_by(name);
    assert!(host.is_some());
    host
}

fn opened_with(lines: &str) -> WorldWithOthers {
    let mut others = WorldWithOthers::of(&[AT_WORK]);
    others.write_the_lines_of_the_user(lines);
    others.start_the_app_again();
    others
}

pub(super) fn holder_of_the_version_before() -> HolderOfATest {
    let mut holder = HolderOfATest::with(tabs(2));
    OLDER.clone_into(&mut holder.version);
    holder.spoken = OF_THE_VERSION_BEFORE;
    holder
}

#[test]
fn an_opened_app_tells_the_relay_of_its_configuration_and_never_that_there_is_none() {
    let mut others = opened_with(NAMES_THE_RELAY);
    others.steps(50);
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
}

#[test]
fn each_configuration_of_the_person_is_told_also_one_that_names_no_relay() {
    let mut others = opened_with(NAMES_THE_RELAY);
    let other = Some(NAME_OF_THE_OTHER_RELAY);
    for saved in [
        ("set relay other.example.org", other),
        ("set relay other.example.org\nset font-size 15", other),
        ("set font-size 15", None),
        (NAMES_THE_RELAY, Some(NAME_OF_THE_RELAY)),
        ("set relay off", None),
        ("set relay relay.example.org/", None),
    ] {
        others.saves_the_lines(saved);
    }
    let relay = named(NAME_OF_THE_RELAY);
    let other = named(NAME_OF_THE_OTHER_RELAY);
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [relay.clone(), other, None, relay, None]
    );
}

#[test]
fn the_default_configuration_tells_no_relay_however_it_came_into_force() {
    let chosen: fn(&mut WorldWithOthers) = WorldWithOthers::chooses_the_default_configuration;
    let by_the_argument: fn(&mut WorldWithOthers) =
        WorldWithOthers::start_the_app_again_with_the_default_configuration;
    let without_a_copy: fn(&mut WorldWithOthers) = |others| {
        others
            .world
            .write_the_configuration_of_the_user(DOES_NOT_WORK);
        fs::remove_dir_all(KeptCopy::in_the_home(&others.world.folder).folder).unwrap();
        others.start_the_app_again();
    };
    let without_a_file: fn(&mut WorldWithOthers) = |others| {
        fs::remove_dir_all(others.world.folder.join(".config/hanji")).unwrap();
        others.start_the_app_again();
    };
    for comes_into_force in [chosen, by_the_argument, without_a_copy, without_a_file] {
        let mut others = opened_with(NAMES_THE_RELAY);
        others.trust.heard.clear();
        comes_into_force(&mut others);
        others.steps(50);
        assert_eq!(others.told_relays_that_differ_from_the_one_before(), []);
        others.attach_to(AT_WORK);
        assert!(others.relay.has_a_member());
    }
}

#[test]
fn a_copy_that_is_used_in_the_place_of_the_files_is_told_as_a_configuration_of_the_person() {
    let mut others = WorldWithOthers::without_a_relay(&[AT_WORK]);
    others.names_the_relay(NAME_OF_THE_RELAY);
    others.trust.heard.clear();
    others
        .world
        .write_the_configuration_of_the_user(DOES_NOT_WORK);
    others.start_the_app_again();
    others.steps(50);
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
    others.attach_to(AT_WORK);
}

#[test]
fn a_configuration_that_does_not_work_leaves_the_relay_as_it_is() {
    let mut others = opened_with(NAMES_THE_RELAY);
    others.attach_to(AT_WORK);
    others.write_the_lines_of_the_user("");
    others
        .world
        .write_the_configuration_of_the_user(DOES_NOT_WORK);
    others.wait_until("the notice of the fault", |others| {
        others.world.notice().is_some()
    });
    others.steps(50);
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
    assert!(others.relay.has_a_member());
}

#[test]
fn a_holder_that_is_reached_again_is_told_the_last_relay_of_the_person() {
    let mut others = opened_with(NAMES_THE_RELAY);
    others.world.end_the_holder();
    others.trust.end();
    others.steps(5);
    others
        .world
        .write_the_configuration_of_the_user(NAMES_THE_OTHER_RELAY_IN_SCHEME);
    let kept = KeptCopy::in_the_home(&others.world.folder);
    others.wait_until("the configuration that was saved", |_| {
        kept.relay().unwrap() == named(NAME_OF_THE_OTHER_RELAY)
    });
    others.chooses_the_default_configuration();
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
    others.trust.begin();
    others.world.begin_the_holder();
    others.time_passes(std::time::Duration::from_secs(2));
    others.wait_until("the holder again", |others| others.trust.is_reached());
    others.steps(50);
    let relays = [NAME_OF_THE_RELAY, NAME_OF_THE_OTHER_RELAY].map(named);
    assert_eq!(others.told_relays_that_differ_from_the_one_before(), relays);
}

#[test]
fn a_holder_of_each_version_before_is_told_no_relay_and_shows_its_tabs() {
    for highest in [2, 3] {
        let mut holder = holder_of_the_version_before();
        holder.spoken = Versions { lowest: 2, highest };
        let mut others = WorldWithOthers::beside(holder, &[AT_WORK]);
        others.write_the_lines_of_the_user(NAMES_THE_RELAY);
        others.start_the_app_again();
        others.steps(50);
        assert_eq!(others.world.holder.agreed_versions.last(), Some(&highest));
        assert_eq!(others.told_relays_that_differ_from_the_one_before(), []);
        assert!(others.trust.is_reached());
        assert_eq!(others.world.rows_shown(0)[0], OF_THIS_COMPUTER);
    }
}

#[test]
fn a_holder_that_speaks_no_version_after_the_one_that_brings_the_relay_is_told_it() {
    let mut holder = HolderOfATest::with(tabs(2));
    holder.spoken = Versions {
        lowest: 2,
        highest: 4,
    };
    let mut others = WorldWithOthers::beside(holder, &[AT_WORK]);
    others.write_the_lines_of_the_user(NAMES_THE_RELAY);
    others.start_the_app_again();
    others.steps(50);
    assert_eq!(others.world.holder.agreed_versions.last(), Some(&4));
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
}

#[test]
fn the_newer_holder_that_takes_over_is_told_the_relay() {
    let mut holder = holder_of_the_version_before();
    holder.answers_a_handover_with = Reason::Busy;
    let mut others = WorldWithOthers::beside(holder, &[AT_WORK]);
    others.world.put_the_program("hanji-holder");
    others.write_the_lines_of_the_user(NAMES_THE_RELAY);
    others.start_the_app_again();
    others.steps(50);
    assert_eq!(others.told_relays_that_differ_from_the_one_before(), []);
    others.world.holder.spoken = SPOKEN;
    others.world.holder.answers_a_handover_with = Reason::HandedOver;
    others.time_passes(std::time::Duration::from_secs(20));
    others.wait_until("the relay of the configuration", |others| {
        !others
            .told_relays_that_differ_from_the_one_before()
            .is_empty()
    });
    let highest = SPOKEN.highest;
    assert_eq!(others.world.holder.agreed_versions.last(), Some(&highest));
    assert_eq!(
        others.told_relays_that_differ_from_the_one_before(),
        [named(NAME_OF_THE_RELAY)]
    );
}
