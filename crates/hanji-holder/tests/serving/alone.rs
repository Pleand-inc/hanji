#![cfg(test)]

use std::fs::{self, Permissions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread;
use std::time::Duration;

use hanji_protocol::purpose::Purpose;

use crate::viewer::first_message;
use crate::world::{World, is_there, wait_until};

const MOMENTS: usize = 100;
const FOLDER_OF_ROOT: &str = "/usr/share";
const BYTES_OF_THE_LONGER_PATH_BEYOND_THE_FOLDER: usize = "/holder.sock".len();

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_second_holder_ends_and_leaves_the_first_one_as_it_is() {
    let world = World::named("second");
    let mut viewer = world.viewer();
    let tab = viewer.opens_lines("exec cat");
    let program = world.programs_that_ran()[0];
    let records = world.file("held/records.json");
    let mut second = world.one_more_holder();
    assert_eq!(second.wait().unwrap().code(), Some(0));
    viewer.ping();
    assert_eq!(world.viewer().tabs, [tab]);
    assert!(is_there(program));
    assert_eq!(world.file("held/records.json"), records);
}

#[test]
fn of_two_holders_that_start_together_one_runs_on() {
    for _ in 0..MOMENTS {
        let mut world = World::planned("together");
        let mut both = [world.one_more_holder(), world.one_more_holder()];
        wait_until("one of the two that ends", || {
            both.iter_mut()
                .any(|holder| holder.try_wait().unwrap().is_some())
        });
        for mut holder in both {
            match holder.try_wait().unwrap() {
                Some(status) => assert_eq!(status.code(), Some(0)),
                None => world.is_served_by(holder),
            }
        }
        world.wait_until_it_listens();
        world.viewer().ping();
    }
}

#[test]
fn the_socket_files_of_a_killed_holder_stop_nothing() {
    let mut world = World::named("stale");
    world.kill();
    assert!(world.socket().exists() && world.socket_for_acts().exists());
    world.start();
    world.viewer().ping();
    assert!(UnixStream::connect(world.socket_for_acts()).is_ok());
}

#[test]
fn a_folder_that_others_may_enter_is_closed_to_them_before_a_socket_is_there() {
    let mut world = World::planned("open");
    fs::create_dir(&world.plan.folder).unwrap();
    fs::set_permissions(&world.plan.folder, Permissions::from_mode(0o755)).unwrap();
    let holder = world.one_more_holder();
    while !world.socket_for_acts().exists() {
        thread::yield_now();
    }
    assert_eq!(mode_of(&world.plan.folder), 0o700);
    world.is_served_by(holder);
    world.wait_until_it_listens();
    world.viewer().ping();
    assert_eq!(mode_of(&world.socket()), 0o600);
    assert_eq!(mode_of(&world.socket_for_acts()), 0o600);
}

#[test]
fn a_folder_that_is_a_link_gets_no_socket() {
    let world = World::planned("link");
    let elsewhere = world.base.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, &world.plan.folder).unwrap();
    assert_ne!(world.one_more_holder().wait().unwrap().code(), Some(0));
    assert_eq!(fs::read_dir(elsewhere).unwrap().count(), 0);
    assert_eq!(world.log()[0].kind, "folder-not-owned");
}

#[test]
fn a_folder_of_another_user_gets_no_socket() {
    let mut world = World::planned("of-another-user");
    world.plan.folder = FOLDER_OF_ROOT.into();
    assert_ne!(world.one_more_holder().wait().unwrap().code(), Some(0));
    assert!(!world.socket().exists() && !world.socket_for_acts().exists());
    assert_eq!(world.log()[0].kind, "folder-not-owned");
}

#[test]
fn a_path_that_is_too_long_for_a_socket_is_named_with_its_length() {
    let mut world = World::planned("long");
    let beside = world.base.as_os_str().len() + "/".len();
    let name = "h".repeat(104 - BYTES_OF_THE_LONGER_PATH_BEYOND_THE_FOLDER - beside);
    world.plan.folder = world.base.join(name);
    assert_ne!(world.one_more_holder().wait().unwrap().code(), Some(0));
    let told = &world.log()[0];
    assert_eq!(
        (told.kind.as_str(), told.length),
        ("socket-path-too-long", Some(104))
    );
    assert!(!world.plan.folder.exists());
}

#[test]
fn a_connection_of_another_user_is_closed_without_a_byte() {
    let mut world = World::planned("stranger");
    world.plan.user += 1;
    world.start();
    for path in [world.socket(), world.socket_for_acts()] {
        let mut stream = UnixStream::connect(path).unwrap();
        stream
            .write_all(&first_message(Purpose::Attach).to_bytes().unwrap())
            .unwrap_or_default();
        if let Err(cause) = stream.set_read_timeout(Some(Duration::from_secs(20))) {
            assert_eq!(cause.kind(), ErrorKind::InvalidInput, "{cause}");
        }
        let mut got = Vec::new();
        stream.read_to_end(&mut got).unwrap_or_default();
        assert_eq!(got, [0_u8; 0]);
    }
    assert!(
        world
            .log()
            .iter()
            .all(|line| line.kind != "viewer-attached")
    );
}
