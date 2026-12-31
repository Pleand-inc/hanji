#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use hanji_configuration::pipe::told::Told;
use hanji_protocol::closing::{Reason, SpokenByTheHolder};
use hanji_protocol::versions::Versions;

use crate::attaching::{
    MILLISECONDS_OF_A_TRY, NOT_STARTED, NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN, VERSION_NOT_COMMON,
    told_reason,
};
use crate::holder_of_a_test::{HolderOfATest, NEWER_THAN_THE_APP, VERSION_OF_THE_APP};
use crate::pressed_keys::command;
use crate::quick_terminal::opened::{holder_that_starts_the_shell, not_attached, requests, show};
use crate::world::{World, tabs};

const OLDER: &str = "0.0.9";
const FROM_2_TO_2: Versions = Versions {
    lowest: 2,
    highest: 2,
};
const FROM_2_TO_3: Versions = Versions {
    lowest: 2,
    highest: 3,
};
const FROM_2_TO_4: Versions = Versions {
    lowest: 2,
    highest: 4,
};
const FROM_2_TO_5: Versions = Versions {
    lowest: 2,
    highest: 5,
};
const FROM_2_TO_6: Versions = Versions {
    lowest: 2,
    highest: 6,
};

fn holder_of_the_version(version: &str) -> HolderOfATest {
    let mut holder = HolderOfATest::with(tabs(1));
    version.clone_into(&mut holder.version);
    holder
}

fn opened_beside(holder: HolderOfATest) -> World {
    let mut world = World::unattached(holder, "");
    world.put_the_program("hanji-holder");
    world.begin_the_holder();
    world.show_the_window();
    world
}

fn version_that_lies_ready(world: &World) -> Option<String> {
    fs::read_to_string(world.folder.join("h/hanji-holder.next")).ok()
}

fn put_in_its_place(world: &World, version: &str) -> (PathBuf, String) {
    put_a_script_in_its_place(world, &format!("echo 'hanji-holder {version} unbuilt'"))
}

fn put_a_script_in_its_place(world: &World, line: &str) -> (PathBuf, String) {
    let place = world.folder.join("h/hanji-holder");
    let text = format!("#!/bin/sh\n{line}\n");
    fs::write(&place, &text).unwrap();
    fs::set_permissions(&place, Permissions::from_mode(0o700)).unwrap();
    (place, text)
}

#[test]
fn an_app_without_a_common_version_asks_for_the_handover_again_when_the_person_tries_again() {
    let mut holder = holder_of_the_version(OLDER);
    holder.turns_away_with = Some(Reason::VersionNotCommon(SpokenByTheHolder {
        versions: Versions {
            lowest: 7,
            highest: 9,
        },
        version_of_the_holder: OLDER.to_owned(),
    }));
    let mut world = opened_beside(holder);
    assert_eq!(told_reason(&world).as_deref(), Some(VERSION_NOT_COMMON));
    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(
        version_that_lies_ready(&world).as_deref(),
        Some("hanji-holder")
    );
    world.wait(30_000);
    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(world.holder.count_of_the_attached, 0);
    assert_eq!(world.notice(), None);

    let mended = "one that passes its trial";
    fs::write(world.folder.join("programs/hanji-holder"), mended).unwrap();
    world.holder.answers_a_handover_with = Reason::HandedOver;
    world.show(10, &["of the new version"]);
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    world.wait(1_000);
    assert_eq!(version_that_lies_ready(&world).as_deref(), Some(mended));
    assert_eq!(world.holder.count_of_the_handovers, 2);
    assert_eq!(world.holder.count_of_the_attached, 1);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.rows_shown(0)[0], "of the new version");
}

#[test]
fn a_busy_holder_has_handed_over_20_seconds_later_without_an_act() {
    let mut holder = holder_of_the_version(OLDER);
    holder.answers_a_handover_with = Reason::Busy;
    let mut world = opened_beside(holder);
    world.show(10, &["meanwhile"]);
    assert_eq!(world.holder.count_of_the_attached, 1);
    assert_eq!(world.rows_shown(0)[0], "meanwhile");
    world.wait(5_000);
    world.holder.answers_a_handover_with = Reason::HandedOver;
    assert_eq!(world.holder.version, OLDER);
    assert_eq!(world.shown_tab(), Some(1));
    for _ in 0..15 {
        world.wait(1_000);
    }
    assert_eq!(world.holder.version, VERSION_OF_THE_APP);
    assert_eq!(world.holder.count_of_the_attached, 2);
    assert_eq!(world.rows_shown(0)[0], "meanwhile");
    assert_eq!(world.notice(), None);
}

#[test]
fn an_app_with_a_newer_version_is_attached_to_that_version_and_asks_no_more() {
    let mut holder = holder_of_the_version(OLDER);
    holder.answers_a_handover_with = Reason::HandedOver;
    let mut world = opened_beside(holder);
    world.wait(30_000);
    assert_eq!(world.holder.version, VERSION_OF_THE_APP);
    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(world.holder.count_of_the_attached, 2);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.notice(), None);
}

#[test]
fn the_holder_of_the_version_0_5_0_gives_its_place_to_that_of_this_app() {
    let mut holder = holder_of_the_version("0.5.0");
    holder.spoken = FROM_2_TO_5;
    holder.answers_a_handover_with = Reason::HandedOver;
    let world = opened_beside(holder);
    assert_eq!(world.holder.version, VERSION_OF_THE_APP);
    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(world.shown_tab(), Some(1));
    assert_eq!(world.notice(), None);
}

#[test]
fn an_app_goes_on_with_a_holder_of_a_version_before_whose_new_version_fails_in_its_trial() {
    for (spoken, agreed) in [
        (FROM_2_TO_2, 2),
        (FROM_2_TO_3, 3),
        (FROM_2_TO_4, 4),
        (FROM_2_TO_5, 5),
        (FROM_2_TO_6, 6),
    ] {
        let mut holder = holder_of_the_version(OLDER);
        holder.spoken = spoken;
        holder.answers_a_handover_with = Reason::TrialFailed;
        let mut world = opened_beside(holder);
        assert_eq!(world.holder.count_of_the_handovers, 1);
        world.press_and_let_go(command("t"));
        world.tell_the_tabs(tabs(2));
        world.holder.accept_the_last_with(2);
        world.settle();
        assert_eq!(world.holder.agreed_versions, [agreed]);
        assert_eq!(world.shown_tab(), Some(2));
    }
}

#[test]
fn an_app_and_a_holder_of_one_build_agree_on_the_version_7() {
    let world = World::of(tabs(1));
    assert_eq!(world.holder.agreed_versions, [7]);
}

#[test]
fn a_holder_of_the_version_5_that_goes_on_is_asked_for_the_quick_terminal() {
    let mut holder = holder_that_starts_the_shell();
    OLDER.clone_into(&mut holder.version);
    holder.spoken = FROM_2_TO_5;
    holder.answers_a_handover_with = Reason::TrialFailed;
    let mut world = not_attached(holder, "");
    world.put_the_program("hanji-holder");
    world.begin_the_holder();
    world.show_the_window();

    show(&mut world);

    assert_eq!(world.holder.count_of_the_handovers, 1);
    assert_eq!(world.holder.agreed_versions, [5]);
    assert_eq!(requests(&world).len(), 1);
}

#[test]
fn the_new_program_of_the_enclave_lies_ready_beside_that_of_the_running_holder() {
    let mut world = World::unattached(holder_of_the_version(OLDER), "");
    let of_the_running_holder = world.folder.join("h/hanji-enclave");
    fs::write(&of_the_running_holder, "of the running version").unwrap();
    world.put_the_program("hanji-holder");
    world.put_the_program("hanji-enclave");

    world.begin_the_holder();
    world.show_the_window();

    assert_eq!(world.holder.count_of_the_handovers, 1);
    let held = |path: PathBuf| fs::read_to_string(path).unwrap();
    assert_eq!(held(of_the_running_holder), "of the running version");
    let ready = world.folder.join("h/hanji-enclave.next");
    assert_eq!(held(ready), "hanji-enclave");
}

#[test]
fn an_app_without_a_newer_version_leaves_the_holder_also_for_its_next_start() {
    for version in [VERSION_OF_THE_APP, NEWER_THAN_THE_APP] {
        let mut world = World::unattached(holder_of_the_version(version), "");
        world.use_the_launchctl("exit 0");
        let (place, text) = put_in_its_place(&world, version);
        world.begin_the_holder();
        world.show_the_window();
        assert_eq!(world.holder.count_of_the_attached, 1);
        assert_eq!(world.holder.count_of_the_handovers, 0);
        world.end_the_holder();
        world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
        assert_eq!(fs::read_to_string(place).unwrap(), text);
        assert_eq!(version_that_lies_ready(&world), None);
    }
}

#[test]
fn an_app_with_a_newer_version_puts_it_in_the_place_of_a_holder_that_does_not_run() {
    let mut world = World::unattached(holder_of_the_version(OLDER), "");
    world.use_the_launchctl("exit 0");
    let (place, _) = put_in_its_place(&world, OLDER);
    world.show_the_window();
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    assert_eq!(fs::read_to_string(place).unwrap(), "hanji-holder");
}

#[test]
fn a_holder_that_does_not_tell_its_version_in_5_seconds_is_replaced_and_started() {
    let mut world = World::unattached(HolderOfATest::with(tabs(1)), "");
    world.use_the_launchctl("exit 0");
    let (place, text) = put_a_script_in_its_place(&world, "exec sleep 60");
    world.show_the_window();
    world.wait(MILLISECONDS_OF_A_TRY - 1);
    assert_eq!(fs::read_to_string(&place).unwrap(), text);
    assert_eq!(told_reason(&world), None);
    world.wait(1);
    assert_eq!(fs::read_to_string(&place).unwrap(), "hanji-holder");
    assert_eq!(told_reason(&world).as_deref(), Some(NOT_STARTED));
    world.wait_for_another_program(|world| !world.asked_of_launchctl().is_empty());
    world.begin_the_holder();
    world.tell(Told::Pressed(NUMBER_OF_THE_BUTTON_THAT_TRIES_AGAIN));
    assert_eq!(world.holder.count_of_the_attached, 1);
}
