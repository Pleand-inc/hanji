#![cfg(test)]

use std::env;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::thread;
use std::time::Duration;

use hanji_channel::EndReason;
use hanji_holder::trusting::{Access, AccessEvent, access_log_beside};
use hanji_protocol::trust::{AnswerToAnAct, LogOfAccess};
use hanji_trust::{Act, Narrowing};

use crate::desk::{Desk, opening};
use crate::device::Device;
use crate::lines_of_access::{file_of, lines_of, waits_for_a_line};
use crate::visit::{Visit, asks};
use crate::visited::Visited;
use crate::world::{World, wait_until};

const MEBIBYTE: usize = 1024 * 1024;
const BYTES_OF_A_BLOCK: usize = 4_096;
const LONG_ENOUGH_TO_WRITE: Duration = Duration::from_millis(500);

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn older(log: &Path) -> PathBuf {
    log.with_file_name("access.log.1")
}

fn writes_a_line(log: &Path) {
    let mut access = Access::begin(log.to_path_buf()).unwrap();
    access.write(AccessEvent::KeysMade, (None, "a line of a test".to_owned()));
    access.write_what_waits();
}

#[test]
fn no_other_user_may_open_a_file_of_the_log_of_access_or_its_folder() {
    let world = World::planned("rights-of-the-log");
    let folder = world.base.join("made-for-the-logs");
    let log = access_log_beside(&folder.join("holder.log"));
    writes_a_line(&log);
    wait_until("the first line", || log.exists());
    assert_eq!(mode_of(&log), 0o600);
    let mut file = OpenOptions::new().append(true).open(&log).unwrap();
    file.write_all(&vec![b'\n'; MEBIBYTE]).unwrap();
    writes_a_line(&log);
    wait_until("the older file", || older(&log).exists() && log.exists());
    assert_eq!(
        [mode_of(&log), mode_of(&older(&log)), mode_of(&folder)],
        [0o600, 0o600, 0o700]
    );
}

#[test]
fn a_full_log_of_access_takes_the_place_of_the_older_one_and_both_hold_at_most_2_mib() {
    let world = World::planned("full-log");
    let log = world.base.join("access.log");
    let full = vec![b'f'; MEBIBYTE];
    fs::write(&log, &full).unwrap();
    fs::write(older(&log), vec![b'o'; MEBIBYTE]).unwrap();
    writes_a_line(&log);
    wait_until("the new line", || {
        fs::read_to_string(&log).is_ok_and(|text| text.contains("a line of a test"))
    });
    assert!(fs::read(older(&log)).unwrap() == full);
    let new = fs::read_to_string(&log).unwrap();
    assert_eq!(new.lines().count(), 1);
    assert!(new.len() + full.len() <= 2 * MEBIBYTE);
}

fn waits_for_the_log(visited: &mut Visited, standing: LogOfAccess) {
    visited
        .app
        .waits_for(&format!("a log with {standing:?}"), |told| {
            told.log_of_access == Some(standing)
        });
}

#[test]
fn a_channel_opens_while_the_log_has_no_right_to_be_written_and_the_app_is_told_until_it_has() {
    let laptop = Device::named("집 맥북", 198);
    let mut visited = Visited::by_the_personal_group_of("log-without-a-right", &[&laptop]);
    waits_for_the_log(&mut visited, LogOfAccess::Written);
    waits_for_a_line(&visited.world, "opened-to-other-devices");
    let log = file_of(&visited.world);
    fs::set_permissions(&log, Permissions::from_mode(0o400)).unwrap();
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    waits_for_the_log(&mut visited, LogOfAccess::LinesAreDropped);

    fs::set_permissions(&log, Permissions::from_mode(0o600)).unwrap();
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    waits_for_the_log(&mut visited, LogOfAccess::Written);
    let lines = lines_of(&visited.world);
    assert!(lines.iter().all(|line| line.event != "channel-opened"));
    let dropped = lines.iter().filter_map(|line| line.dropped_before);
    assert_eq!(dropped.collect::<Vec<_>>(), [1]);
}

struct SmallDisk {
    folder: PathBuf,
    place: PathBuf,
}

fn hdiutil(arguments: &[&str]) {
    let status = Command::new("/usr/bin/hdiutil")
        .args(arguments)
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "hdiutil {arguments:?}");
}

impl SmallDisk {
    fn new() -> Self {
        let temporary = fs::canonicalize(env::temp_dir()).unwrap();
        let folder = temporary.join(format!("ht-{}-small-disk", process::id()));
        let image = folder.join("small.dmg");
        let place = folder.join("small");
        fs::create_dir_all(&place).unwrap();
        let (image, at) = (image.to_str().unwrap(), place.to_str().unwrap());
        hdiutil(&["create", "-size", "4m", "-fs", "HFS+", image]);
        hdiutil(&["attach", image, "-nobrowse", "-mountpoint", at]);
        Self { folder, place }
    }

    fn filler(&self) -> PathBuf {
        self.place.join("filler")
    }

    fn is_full(&self) {
        let mut filler = File::create(self.filler()).unwrap();
        for length in [MEBIBYTE, BYTES_OF_A_BLOCK, 1] {
            while filler.write_all(&vec![0; length]).is_ok() {}
        }
    }

    fn has_room_again(&self) {
        fs::remove_file(self.filler()).unwrap();
    }
}

impl Drop for SmallDisk {
    fn drop(&mut self) {
        Command::new("/usr/bin/hdiutil")
            .args(["detach", "-force"])
            .arg(&self.place)
            .stdout(Stdio::null())
            .status()
            .map_or_else(drop, drop);
        fs::remove_dir_all(&self.folder).unwrap_or_default();
    }
}

fn ends_its_last_block(log: &Path) {
    let length = usize::try_from(fs::metadata(log).unwrap().len()).unwrap();
    let left = length.next_multiple_of(BYTES_OF_A_BLOCK) - length;
    let mut file = OpenOptions::new().append(true).open(log).unwrap();
    file.write_all(&vec![b'\n'; left]).unwrap();
}

fn leaves(mut visit: Visit, visited: &mut Visited) {
    visit.channel.end(EndReason::WindowLeft);
    while !visit.channel.is_over() {
        visit.goes_on(&mut visited.relay);
    }
    visited.app.waits_for("a device that is gone", |told| {
        told.attached.as_ref().is_some_and(Vec::is_empty)
    });
}

#[test]
fn channels_and_terminals_go_on_while_the_disk_of_the_logs_is_full_and_the_lines_are_counted() {
    let laptop = Device::named("집 맥북", 199);
    let mut world = World::planned("full-disk");
    let disk = SmallDisk::new();
    world.plan.log = disk.place.join("logs/holder.log");
    world.start();
    let mut visited = Visited::in_the_world_of_an_app(world, &[&laptop]);
    waits_for_a_line(&visited.world, "opened-to-other-devices");
    ends_its_last_block(&file_of(&visited.world));
    disk.is_full();

    let mut first = visited.is_asked_by(&laptop).opened();
    first.is_greeted(&mut visited.relay);
    waits_for_the_log(&mut visited, LogOfAccess::LinesAreDropped);
    leaves(first, &mut visited);
    let mut here = Desk::at_the_computer(&visited.world);
    let agent = here.opens(opening("echo ready; exec cat")).agent;
    here.looks_at(&[agent]);
    here.until_it_shows(agent, "ready");
    let way = (visited.group, &visited.person.card);
    let mut second = asks(&laptop, way, &mut visited.relay).opened();
    second.is_greeted(&mut visited.relay);
    here.types(agent, "typed on a full disk\n");
    here.until_it_shows(agent, "typed on a full disk");
    leaves(second, &mut visited);
    thread::sleep(LONG_ENOUGH_TO_WRITE);

    disk.has_room_again();
    let turns_off = Act::Narrow(Narrowing::TurnOff);
    assert_eq!(visited.app.does(&turns_off), AnswerToAnAct::Accepted);
    waits_for_the_log(&mut visited, LogOfAccess::Written);
    let last = lines_of(&visited.world).pop().unwrap();
    assert_eq!(last.event, "closed-to-other-devices");
    assert_eq!(last.dropped_before, Some(4));
    drop(visited);
    drop(disk);
}
