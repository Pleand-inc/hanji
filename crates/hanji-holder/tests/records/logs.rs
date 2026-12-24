#![cfg(test)]

use std::fs;
use std::io;
use std::path::Path;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::log::{End, Event, HandoverStep, SystemError, log_in};
use hanji_holder::records::{Keeping, Kept, News, Opening, Records, Shelf, SystemDisk};

use crate::disks::{Act, TroubledDisk};
use crate::holder::{holder_over, news_until};
use crate::room::{Room, mode_of, set_mode};

const LOG: &str = "holder.log";
const OLDER: &str = "holder.log.1";
const LONGEST_WAIT: Duration = Duration::from_secs(20);
const BYTES_OF_A_FULL_FILE: usize = 1024 * 1024;
const BEGINNING_OF_A_LINE: &str = "{\"time\":\"2026-12-22T07:25:11.123Z\",";

fn viewer_attached(viewer: u64) -> Event {
    Event::ViewerAttached { viewer }
}

fn wait_until_the_thread_is_here(keeping: &mut Keeping) {
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(Records::default(), now);
    news_until(keeping, now, |news| matches!(news, News::Settled { .. }));
}

fn lines_after_the_time(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| {
            let (time, rest) = line.split_once("Z\",").unwrap();
            assert!(time.starts_with("{\"time\":\"20"));
            rest.to_owned()
        })
        .collect()
}

fn assert_the_entries_are(room: &str, cases: Vec<(Event, &str)>) {
    let room = Room::for_the_test(room);
    let (events, lines): (Vec<_>, Vec<_>) = cases.into_iter().unzip();
    assert_eq!(log_of(&room, events), lines);
}

fn log_of(room: &Room, events: Vec<Event>) -> Vec<String> {
    let keeping = holder_over(SystemDisk, room.path());
    let mut log = keeping.log();
    for event in events {
        log.write(event);
    }
    keeping.end(LONGEST_WAIT).unwrap();
    lines_after_the_time(&room.at(LOG))
}

#[test]
fn the_log_lies_in_the_log_folder_of_the_user() {
    assert_eq!(
        log_in(Path::new("/Users/me")),
        Path::new("/Users/me/Library/Logs/hanji/holder.log")
    );
}

#[test]
fn each_kind_of_event_has_an_entry_with_what_belongs_to_it() {
    let version = "0.1.0";
    let cases = vec![
        (
            Event::HolderStarted {
                version,
                process: 12,
            },
            r#""kind":"holder-started","version":"0.1.0","process":12}"#,
        ),
        (
            Event::ProgramStarted { process: 34 },
            r#""kind":"program-started","process":34}"#,
        ),
        (
            Event::ProgramEnded {
                process: 34,
                end: End::Status(3),
            },
            r#""kind":"program-ended","process":34,"end":{"status":3}}"#,
        ),
        (
            Event::ProgramEnded {
                process: 34,
                end: End::Signal(9),
            },
            r#""kind":"program-ended","process":34,"end":{"signal":9}}"#,
        ),
        (
            viewer_attached(5),
            r#""kind":"viewer-attached","viewer":5}"#,
        ),
        (
            Event::ViewerLeft { viewer: 5 },
            r#""kind":"viewer-left","viewer":5}"#,
        ),
        (
            Event::RequestFailed {
                result: "no-terminal",
                error: Some(SystemError::from(&io::Error::from_raw_os_error(28))),
            },
            r#""kind":"request-failed","result":"no-terminal","error":{"number":28,"text":"No space left on device (os error 28)"}}"#,
        ),
        (
            Event::LimitReached {
                limit: "too-many-tabs",
            },
            r#""kind":"limit-reached","limit":"too-many-tabs"}"#,
        ),
        (
            Event::EngineFailed { terminal: 6 },
            r#""kind":"engine-failed","terminal":6}"#,
        ),
        (
            Event::HolderEnded { version, status: 0 },
            r#""kind":"holder-ended","version":"0.1.0","status":0}"#,
        ),
    ];
    assert_the_entries_are("events", cases);
}

#[test]
fn each_step_of_a_handover_has_an_entry() {
    let version = "0.1.0";
    let handover = |step| Event::Handover { version, step };
    let cases = vec![
        (
            handover(HandoverStep::Asked),
            r#""kind":"handover","version":"0.1.0","step":"asked"}"#,
        ),
        (
            handover(HandoverStep::Refused("busy")),
            r#""kind":"handover","version":"0.1.0","step":{"refused":"busy"}}"#,
        ),
        (
            handover(HandoverStep::StateWritten),
            r#""kind":"handover","version":"0.1.0","step":"state-written"}"#,
        ),
        (
            handover(HandoverStep::TrialSucceeded),
            r#""kind":"handover","version":"0.1.0","step":"trial-succeeded"}"#,
        ),
        (
            handover(HandoverStep::PlaceGivenUp),
            r#""kind":"handover","version":"0.1.0","step":"place-given-up"}"#,
        ),
        (
            handover(HandoverStep::NewVersionNotStarted),
            r#""kind":"handover","version":"0.1.0","step":"new-version-not-started"}"#,
        ),
        (
            handover(HandoverStep::TookOver),
            r#""kind":"handover","version":"0.1.0","step":"took-over"}"#,
        ),
        (
            handover(HandoverStep::ScreenLost),
            r#""kind":"handover","version":"0.1.0","step":"screen-lost"}"#,
        ),
    ];
    assert_the_entries_are("handover-steps", cases);
}

#[test]
fn each_fault_of_the_files_of_the_holder_has_an_entry() {
    let cases = vec![
        (Event::FolderNotOwned, r#""kind":"folder-not-owned"}"#),
        (
            Event::SocketPathTooLong { length: 104 },
            r#""kind":"socket-path-too-long","length":104}"#,
        ),
        (
            Event::NotSaved {
                kept: Kept::Trust,
                error: None,
            },
            r#""kind":"not-saved","kept":"trust","error":null}"#,
        ),
        (
            Event::Saved { kept: Kept::Tabs },
            r#""kind":"saved","kept":"tabs"}"#,
        ),
        (Event::SetAside, r#""kind":"set-aside"}"#),
    ];
    assert_the_entries_are("faults", cases);
}

#[test]
fn the_files_of_the_log_are_for_their_user_alone() {
    let room = Room::for_the_test("modes-of-the-log");
    fs::write(room.at(LOG), vec![b'x'; BYTES_OF_A_FULL_FILE - 1]).unwrap();
    set_mode(&room.at(LOG), 0o600);
    log_of(&room, vec![viewer_attached(1)]);
    assert_eq!(mode_of(&room.at(LOG)), 0o600);
    assert_eq!(mode_of(&room.at(OLDER)), 0o600);
    set_mode(&room.at(LOG), 0o644);
    log_of(&room, vec![viewer_attached(2)]);
    assert_eq!(mode_of(&room.at(LOG)), 0o600);
}

#[test]
fn a_full_log_becomes_the_older_one() {
    let room = Room::for_the_test("full-log");
    let full = vec![b'x'; BYTES_OF_A_FULL_FILE];
    fs::write(room.at(LOG), &full).unwrap();
    fs::write(room.at(OLDER), "of before").unwrap();
    let lines = log_of(&room, vec![viewer_attached(1), viewer_attached(2)]);
    assert_eq!(
        lines,
        [
            r#""kind":"viewer-attached","viewer":1}"#,
            r#""kind":"viewer-attached","viewer":2}"#
        ]
    );
    assert!(fs::read(room.at(OLDER)).unwrap() == full);
    let files = fs::read_dir(room.path()).unwrap().count();
    assert_eq!(files, 2);
}

#[test]
fn a_log_takes_the_entry_that_fills_it_to_the_last_byte() {
    let room = Room::for_the_test("last-byte-of-the-log");
    let entry = r#""kind":"viewer-attached","viewer":1}"#;
    let length = BEGINNING_OF_A_LINE.len() + entry.len() + 1;
    fs::write(room.at(LOG), vec![b'x'; BYTES_OF_A_FULL_FILE - length]).unwrap();
    let keeping = holder_over(SystemDisk, room.path());
    keeping.log().write(viewer_attached(1));
    keeping.end(LONGEST_WAIT).unwrap();
    let filled = fs::metadata(room.at(LOG)).unwrap().len();
    assert_eq!(filled, u64::try_from(BYTES_OF_A_FULL_FILE).unwrap());
    assert!(!room.at(OLDER).exists());
}

#[test]
fn a_failed_start_is_logged_without_the_words_of_its_folder_and_its_program() {
    let room = Room::for_the_test("secret");
    let of_the_folder = fs::read_dir(room.at("s3cr3t-7f")).unwrap_err();
    let of_the_program = io::Error::other("no s3cr3t-7f was found");
    let lines = log_of(
        &room,
        vec![
            Event::RequestFailed {
                result: "folder-missing",
                error: Some(SystemError::from(&of_the_folder)),
            },
            Event::RequestFailed {
                result: "command-missing",
                error: Some(SystemError::from(&of_the_program)),
            },
        ],
    );
    assert_eq!(
        lines,
        [
            r#""kind":"request-failed","result":"folder-missing","error":{"number":2,"text":"No such file or directory (os error 2)"}}"#,
            r#""kind":"request-failed","result":"command-missing","error":{"number":null,"text":"other error"}}"#,
        ]
    );
}

#[test]
fn the_first_entry_after_the_log_can_be_opened_counts_the_dropped_ones() {
    let room = Room::for_the_test("closed-log");
    fs::write(room.at("in-the-way"), "").unwrap();
    let path = room.at("in-the-way/hanji/holder.log");
    let mut shelf = Shelf::in_folder(room.path(), SystemDisk);
    let opening = Opening::of_what_was_found(shelf.read_records(), Vec::new());
    let mut keeping = Keeping::start(shelf, &path, opening).unwrap();
    let mut log = keeping.log();
    log.write(viewer_attached(1));
    log.write(viewer_attached(2));
    wait_until_the_thread_is_here(&mut keeping);
    fs::remove_file(room.at("in-the-way")).unwrap();
    log.write(viewer_attached(3));
    log.write(viewer_attached(4));
    keeping.end(LONGEST_WAIT).unwrap();
    assert_eq!(
        lines_after_the_time(&path),
        [
            r#""kind":"viewer-attached","viewer":3,"dropped_before":2}"#,
            r#""kind":"viewer-attached","viewer":4}"#
        ]
    );
    assert_eq!(mode_of(path.parent().unwrap()), 0o700);
}

#[test]
fn the_entry_after_a_full_disk_says_that_three_were_dropped() {
    let room = Room::for_the_test("full-disk-of-the-log");
    let full = room.at("full");
    fs::write(&full, "").unwrap();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Append && full.exists() {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    });
    let mut keeping = holder_over(disk, room.path());
    let mut log = keeping.log();
    for viewer in 1..=3 {
        log.write(viewer_attached(viewer));
    }
    wait_until_the_thread_is_here(&mut keeping);
    fs::remove_file(room.at("full")).unwrap();
    log.write(viewer_attached(4));
    keeping.end(LONGEST_WAIT).unwrap();
    assert_eq!(
        lines_after_the_time(&room.at(LOG)),
        [r#""kind":"viewer-attached","viewer":4,"dropped_before":3}"#]
    );
}

#[test]
fn entries_beyond_those_that_may_wait_for_a_disk_are_counted_as_dropped() {
    let room = Room::for_the_test("log-behind-the-disk");
    let (is_held, sees_it_held) = channel::<()>();
    let (goes_on, waits) = channel::<()>();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Append && is_held.send(()).is_ok() && waits.recv().is_err() {
            return Ok(());
        }
        Ok(())
    });
    let keeping = holder_over(disk, room.path());
    let mut log = keeping.log();
    log.write(viewer_attached(0));
    sees_it_held.recv_timeout(LONGEST_WAIT).unwrap();
    let that_may_wait = 1024;
    for viewer in 1..=that_may_wait + 5 {
        log.write(viewer_attached(viewer));
    }
    drop(goes_on);
    let begun = Instant::now();
    let taken = usize::try_from(that_may_wait).unwrap() + 1;
    while fs::read_to_string(room.at(LOG)).map_or(0, |text| text.lines().count()) < taken {
        assert!(begun.elapsed() < LONGEST_WAIT);
        thread::sleep(Duration::from_millis(1));
    }
    log.write(viewer_attached(9999));
    keeping.end(LONGEST_WAIT).unwrap();
    assert_eq!(
        lines_after_the_time(&room.at(LOG)).last().unwrap(),
        r#""kind":"viewer-attached","viewer":9999,"dropped_before":5}"#
    );
}

#[test]
fn records_that_stop_and_start_being_saved_are_logged_once_each() {
    let room = Room::for_the_test("logged-standing");
    let full = room.at("full");
    fs::write(&full, "").unwrap();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Write && full.exists() {
            return Err(io::Error::from_raw_os_error(28));
        }
        Ok(())
    });
    let mut keeping = holder_over(disk, room.path());
    let begun = Instant::now();
    keeping.change_tabs(Records::default(), begun);
    let mut now = begun;
    for _ in 0..3 {
        now = keeping.wakes_at().unwrap();
        keeping.turn(now).unwrap();
        while keeping
            .wakes_at()
            .is_none_or(|next| next <= now + Duration::from_secs(1))
        {
            assert!(begun.elapsed() < LONGEST_WAIT);
            keeping.turn(now).unwrap();
        }
    }
    fs::remove_file(room.at("full")).unwrap();
    now += Duration::from_secs(10);
    news_until(&mut keeping, now, |news| {
        matches!(news, News::Stands { .. })
    });
    keeping.end(LONGEST_WAIT).unwrap();
    assert_eq!(
        lines_after_the_time(&room.at(LOG)),
        [
            r#""kind":"not-saved","kept":"tabs","error":{"number":28,"text":"No space left on device (os error 28)"}}"#,
            r#""kind":"saved","kept":"tabs"}"#
        ]
    );
}
