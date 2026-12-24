#![cfg(test)]

use std::fs;
use std::io::{self, Read};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use hanji_holder::records::{Disk, Failure, Fate, Kept, News, Records, Standing, SystemDisk, Tab};

use crate::disks::{Act, DiskThatLosesItsPower, TroubledDisk};
use crate::holder::{found_in, holder_over, news_until, records_of, records_with_everything, tab};
use crate::room::{Room, mode_of};

const LONGEST_WAIT: Duration = Duration::from_secs(20);
const SHORT_LOOK: Duration = Duration::from_millis(200);

fn stands(standing: Standing) -> News {
    News::Stands {
        kept: Kept::Tabs,
        standing,
    }
}

fn is_settled(news: &News) -> bool {
    matches!(news, News::Settled { .. })
}

fn is_the_standing(news: &News) -> bool {
    matches!(news, News::Stands { .. })
}

fn disk_without_room_while(full: &Path) -> impl Disk + Send + 'static {
    let full = full.to_path_buf();
    TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Write && full.exists() {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    })
}

fn disk_that_answers_no_write_until_it_is_told() -> (impl Disk + Send + 'static, Sender<()>) {
    let (goes_on, waits) = channel::<()>();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Write && waits.recv().is_err() {
            return Ok(());
        }
        Ok(())
    });
    (disk, goes_on)
}

#[test]
fn the_next_holder_has_each_tab_as_it_was_recorded() {
    let room = Room::for_the_test("round-trip");
    let mut keeping = holder_over(SystemDisk, room.path());
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(records_with_everything(), now);
    news_until(&mut keeping, now, is_settled);
    assert_eq!(found_in(room.path()).records, records_with_everything());
}

#[test]
fn the_files_are_for_their_user_alone() {
    let room = Room::for_the_test("modes-of-records");
    let mut keeping = holder_over(SystemDisk, room.path());
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(records_with_everything(), now);
    news_until(&mut keeping, now, is_settled);
    assert_eq!(mode_of(&room.at("records.json")), 0o600);
    assert_eq!(mode_of(&room.at("highest-tab-number")), 0o600);
}

#[test]
fn a_tab_that_was_closed_is_gone_when_the_power_goes_at_the_answer() {
    let room = Room::for_the_test("power-at-the-answer");
    let (folder, after_the_loss) = (room.at("hanji"), room.at("after"));
    let disk = DiskThatLosesItsPower::new(&folder, &after_the_loss);
    let mut keeping = holder_over(disk, &folder);
    let now = Instant::now();
    for tabs in [vec![tab(1, "a"), tab(2, "b")], vec![tab(1, "a")]] {
        keeping.change_tabs_before_an_answer(records_of(tabs.clone()), now);
        news_until(&mut keeping, now, is_settled);
        let next = found_in(&after_the_loss);
        assert_eq!(next.records.tabs, tabs);
        assert_eq!(next.records.highest_tab_number, 2);
        let number = fs::read_to_string(after_the_loss.join("highest-tab-number")).unwrap();
        assert_eq!(number, "2\n");
    }
}

fn assert_a_change_without_a_request_is_saved(room: &str, changed: Tab) {
    let room = Room::for_the_test(room);
    let mut keeping = holder_over(SystemDisk, room.path());
    let begun = Instant::now();
    keeping.change_tabs(records_of(vec![changed.clone()]), begun);
    assert_eq!(keeping.turn(begun).unwrap(), []);
    let due = keeping.wakes_at().unwrap();
    assert!(due < begun + Duration::from_secs(1));
    keeping.turn(due).unwrap();
    keeping.end(Duration::from_secs(20)).unwrap();
    assert_eq!(found_in(room.path()).records.tabs, [changed]);
}

#[test]
fn a_title_is_on_disk_within_a_second() {
    assert_a_change_without_a_request_is_saved(
        "title",
        Tab {
            given_name: None,
            name_of_its_title: Some("Fix the login".to_owned()),
            ..tab(1, "")
        },
    );
}

#[test]
fn a_session_is_on_disk_within_a_second() {
    assert_a_change_without_a_request_is_saved(
        "session",
        Tab {
            session: Some("s1".to_owned()),
            ..tab(1, "a")
        },
    );
}

#[test]
fn an_end_writes_the_change_that_still_waits() {
    let room = Room::for_the_test("end-with-a-change");
    let mut keeping = holder_over(SystemDisk, room.path());
    keeping.change_tabs(records_of(vec![tab(1, "a")]), Instant::now());
    keeping.end(Duration::from_secs(20)).unwrap();
    assert_eq!(found_in(room.path()).records.tabs, [tab(1, "a")]);
}

#[test]
fn an_end_tells_that_the_last_change_was_not_written() {
    let room = Room::for_the_test("end-on-a-full-disk");
    fs::write(room.at("full"), "").unwrap();
    let mut keeping = holder_over(disk_without_room_while(&room.at("full")), room.path());
    keeping.change_tabs(records_of(vec![tab(1, "a")]), Instant::now());
    let failure = keeping.end(Duration::from_secs(20)).unwrap_err();
    assert!(matches!(failure, Failure::NotWritten(_)));
}

#[test]
fn an_end_does_not_wait_for_a_disk_that_does_not_answer() {
    let room = Room::for_the_test("end-on-a-held-disk");
    let (goes_on, waits) = channel::<()>();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if matches!(act, Act::Write | Act::Append) {
            waits.recv().map_err(io::Error::other)?;
        }
        Ok(())
    });
    let mut keeping = holder_over(disk, room.path());
    keeping.change_tabs(records_of(vec![tab(1, "a")]), Instant::now());
    let failure = keeping.end(Duration::from_millis(50)).unwrap_err();
    assert!(matches!(failure, Failure::NotEndedInTime));
    drop(goes_on);
}

#[test]
fn a_viewer_that_comes_while_the_records_cannot_be_saved_learns_of_it() {
    let room = Room::for_the_test("full-disk-and-a-viewer");
    fs::write(room.at("full"), "").unwrap();
    let mut keeping = holder_over(disk_without_room_while(&room.at("full")), room.path());
    let now = Instant::now();
    assert_eq!(keeping.standing_of(Kept::Tabs), Standing::Saved);
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), now);
    news_until(&mut keeping, now, is_the_standing);
    keeping.turn(now + Duration::from_secs(5)).unwrap();
    assert_eq!(keeping.standing_of(Kept::Tabs), Standing::NotSaved);
    assert_eq!(keeping.standing_of(Kept::Trust), Standing::Saved);
}

#[test]
fn a_change_on_a_disk_that_does_not_answer_is_settled_after_a_second() {
    let room = Room::for_the_test("held-disk");
    let (disk, goes_on) = disk_that_answers_no_write_until_it_is_told();
    let mut keeping = holder_over(disk, room.path());
    let begun = Instant::now();
    let number = keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), begun);
    assert_eq!(keeping.turn(begun).unwrap(), []);
    assert_eq!(keeping.wakes_at(), Some(begun + Duration::from_secs(1)));
    let after_a_second = begun + Duration::from_secs(1);
    assert_eq!(
        keeping.turn(after_a_second).unwrap(),
        [
            News::Stands {
                kept: Kept::Tabs,
                standing: Standing::NotSaved
            },
            News::Settled {
                kept: Kept::Tabs,
                number,
                fate: Fate::NotSaved
            }
        ]
    );
    drop(goes_on);
    assert_eq!(
        news_until(&mut keeping, after_a_second, is_the_standing),
        [News::Stands {
            kept: Kept::Tabs,
            standing: Standing::Saved
        }]
    );
}

#[test]
fn a_change_during_a_write_is_written_after_it_and_only_then_told_as_saved() {
    let room = Room::for_the_test("change-during-a-write");
    let (begins, begun_writes) = channel();
    let (goes_on, waits) = channel::<()>();
    let disk = TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Write && path.ends_with("records.json.new") {
            begins.send(()).map_err(io::Error::other)?;
            waits.recv().map_err(io::Error::other)?;
        }
        Ok(())
    });
    let mut keeping = holder_over(disk, room.path());
    let begun = Instant::now();
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), begun);
    keeping.turn(begun).unwrap();
    begun_writes.recv_timeout(LONGEST_WAIT).unwrap();
    let later = begun + Duration::from_secs(2);
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "b")]), later);
    let told = keeping.turn(later).unwrap();
    assert!(told.contains(&stands(Standing::NotSaved)), "{told:?}");
    assert!(begun_writes.recv_timeout(SHORT_LOOK).is_err());
    goes_on.send(()).unwrap();
    let mut told = Vec::new();
    while begun_writes.try_recv().is_err() {
        assert!(begun.elapsed() < LONGEST_WAIT);
        told.extend(keeping.turn(later).unwrap());
    }
    told.extend(keeping.turn(later).unwrap());
    assert!(!told.iter().any(is_the_standing), "{told:?}");
    assert_eq!(found_in(room.path()).records.tabs, [tab(1, "a")]);
    goes_on.send(()).unwrap();
    let told = news_until(&mut keeping, later, is_the_standing);
    assert_eq!(told, [stands(Standing::Saved)]);
    assert_eq!(found_in(room.path()).records.tabs, [tab(1, "b")]);
}

#[test]
fn records_are_saved_within_ten_seconds_after_a_full_disk_has_room_again() {
    let room = Room::for_the_test("full-for-a-while");
    fs::write(room.at("full"), "").unwrap();
    let mut keeping = holder_over(disk_without_room_while(&room.at("full")), room.path());
    let begun = Instant::now();
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), begun);
    news_until(&mut keeping, begun, is_the_standing);
    let next_try = keeping.wakes_at().unwrap();
    assert_eq!(next_try, begun + Duration::from_secs(10));
    fs::remove_file(room.at("full")).unwrap();
    let news = news_until(&mut keeping, next_try, is_the_standing);
    assert_eq!(
        news,
        [News::Stands {
            kept: Kept::Tabs,
            standing: Standing::Saved
        }]
    );
    assert_eq!(found_in(room.path()).records.tabs, [tab(1, "a")]);
}

#[test]
fn the_loop_is_woken_by_an_outcome() {
    let room = Room::for_the_test("wakes");
    let mut keeping = holder_over(SystemDisk, room.path());
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(Records::default(), now);
    keeping.turn(now).unwrap();
    let mut wakes = UnixStream::from(keeping.as_fd().try_clone_to_owned().unwrap());
    wakes.set_nonblocking(false).unwrap();
    wakes
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    wakes.read_exact(&mut [0]).unwrap();
    wakes.set_nonblocking(true).unwrap();
    assert!(keeping.turn(now).unwrap().iter().any(is_settled));
}
