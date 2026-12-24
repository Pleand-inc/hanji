#![cfg(test)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use hanji_holder::records::{
    ChangeNumber, Disk, Fate, Keeping, Kept, News, Shelf, Standing, SystemDisk,
};

use crate::disks::{Act, DiskThatLosesItsPower, TroubledDisk};
use crate::holder::{found_in, holder_over, news_until, records_of, tab};
use crate::room::{Room, mode_of};

const BEFORE: &[u8] = b"one device";
const WITH_A_DEVICE: &[u8] = b"two devices";
const WITHOUT_A_DEVICE: &[u8] = b"no device";
const LONGEST_WAIT_FOR_THE_DISK: Duration = Duration::from_secs(20);

fn settled(number: ChangeNumber, fate: Fate) -> News {
    News::Settled {
        kept: Kept::Trust,
        number,
        fate,
    }
}

fn is_settled(news: &News) -> bool {
    matches!(news, News::Settled { .. })
}

fn holder_that_trusts_one_device(disk: impl Disk + Send + 'static, folder: &Path) -> Keeping {
    fs::create_dir_all(folder.join("trust")).unwrap();
    fs::write(folder.join("trust/trust"), BEFORE).unwrap();
    holder_over(disk, folder)
}

fn disk_that_refuses(refused: Act, full: &Path) -> impl Disk + Send + 'static {
    let full = full.to_path_buf();
    TroubledDisk(move |act: Act, path: &Path| {
        let is_of_the_trust = path.components().any(|part| part.as_os_str() == "trust");
        if act == refused && is_of_the_trust && full.exists() {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    })
}

#[test]
fn an_accepted_change_of_the_trust_outlives_a_loss_of_power() {
    let room = Room::for_the_test("trust-and-power");
    let (folder, after_the_loss) = (room.at("hanji"), room.at("after"));
    let disk = DiskThatLosesItsPower::new(&folder, &after_the_loss);
    let mut keeping = holder_that_trusts_one_device(disk, &folder);
    let now = Instant::now();

    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::OnDisk)]);
    assert_eq!(found_in(&after_the_loss).trust, WITH_A_DEVICE);

    let number = keeping.take_trust_away(WITHOUT_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::OnDisk)]);
    assert_eq!(found_in(&after_the_loss).trust, WITHOUT_A_DEVICE);
    assert_eq!(mode_of(&folder.join("trust/trust")), 0o600);
}

#[test]
fn an_offer_on_a_full_disk_is_taken_back_and_not_tried_again() {
    let room = Room::for_the_test("offer-on-a-full-disk");
    fs::write(room.at("full"), "").unwrap();
    let disk = disk_that_refuses(Act::Write, &room.at("full"));
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let now = Instant::now();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::TakenBack)]);
    assert_eq!(keeping.standing_of(Kept::Trust), Standing::Saved);
    assert_eq!(keeping.wakes_at(), None);
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

#[test]
fn a_removal_on_a_full_disk_is_told_and_on_disk_within_ten_seconds_after_it_has_room() {
    let room = Room::for_the_test("removal-on-a-full-disk");
    fs::write(room.at("full"), "").unwrap();
    let disk = disk_that_refuses(Act::Write, &room.at("full"));
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let begun = Instant::now();
    let number = keeping.take_trust_away(WITHOUT_A_DEVICE.to_vec(), begun);
    let news = news_until(&mut keeping, begun, is_settled);
    assert_eq!(
        news,
        [
            News::Stands {
                kept: Kept::Trust,
                standing: Standing::NotSaved
            },
            settled(number, Fate::NotSaved)
        ]
    );
    fs::remove_file(room.at("full")).unwrap();
    let next_try = keeping.wakes_at().unwrap();
    assert_eq!(next_try, begun + Duration::from_secs(10));
    news_until(&mut keeping, next_try, |news| {
        matches!(
            news,
            News::Stands {
                standing: Standing::Saved,
                ..
            }
        )
    });
    assert_eq!(found_in(room.path()).trust, WITHOUT_A_DEVICE);
}

#[test]
fn an_offer_that_was_taken_back_does_not_reach_its_place_when_the_disk_answers_late() {
    let room = Room::for_the_test("late-offer");
    let (goes_on, waits) = channel::<()>();
    let disk = TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Write && waits.recv().is_err() {
            return Ok(());
        }
        Ok(())
    });
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let long_ago = Instant::now().checked_sub(Duration::from_secs(2)).unwrap();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), long_ago);
    assert_eq!(keeping.turn(long_ago).unwrap(), []);
    let after_a_second = long_ago + Duration::from_secs(1);
    assert_eq!(
        keeping.turn(after_a_second).unwrap(),
        [settled(number, Fate::TakenBack)]
    );
    drop(goes_on);
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), after_a_second);
    news_until(&mut keeping, after_a_second, is_settled);
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

#[test]
fn an_offer_that_may_be_on_disk_is_written_over_with_what_is_in_force() {
    let room = Room::for_the_test("perhaps-written-offer");
    fs::write(room.at("full"), "").unwrap();
    let folder_of_the_trust = room.at("trust");
    let full = room.at("full");
    let disk = TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Synchronise && path == folder_of_the_trust && full.exists() {
            fs::remove_file(&full)?;
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    });
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let now = Instant::now();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::TakenBack)]);
    keeping.end(Duration::from_secs(20)).unwrap();
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

fn disk_that_takes_nothing_after(
    folder_of_the_trust: PathBuf,
    names_are_kept: impl Fn() -> io::Result<()> + Send + 'static,
) -> impl Disk + Send + 'static {
    let mut takes_nothing = false;
    TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Synchronise && path == folder_of_the_trust {
            takes_nothing = true;
            return names_are_kept();
        }
        if act == Act::Write && takes_nothing && path.starts_with(&folder_of_the_trust) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    })
}

#[test]
fn an_offer_that_was_refused_is_not_in_its_place_for_the_next_holder() {
    let room = Room::for_the_test("refused-offer");
    let disk =
        disk_that_takes_nothing_after(room.at("trust"), || Err(io::ErrorKind::StorageFull.into()));
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let now = Instant::now();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::TakenBack)]);
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

#[test]
fn the_first_offer_leaves_no_trust_when_it_was_refused() {
    let room = Room::for_the_test("refused-first-offer");
    let disk =
        disk_that_takes_nothing_after(room.at("trust"), || Err(io::ErrorKind::StorageFull.into()));
    let mut keeping = holder_over(disk, room.path());
    let now = Instant::now();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::TakenBack)]);
    let trust = Shelf::in_folder(room.path(), SystemDisk).read_trust();
    assert_eq!(trust.unwrap(), None);
}

#[test]
fn an_offer_whose_place_is_kept_too_late_gives_the_place_back() {
    let room = Room::for_the_test("place-kept-late");
    let now = Instant::now();
    let after_a_second = now + Duration::from_secs(1);
    let disk = disk_that_takes_nothing_after(room.at("trust"), move || {
        thread::sleep(after_a_second.saturating_duration_since(Instant::now()));
        Ok(())
    });
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    assert_eq!(keeping.turn(now).unwrap(), []);
    assert_eq!(
        keeping.turn(after_a_second).unwrap(),
        [settled(number, Fate::TakenBack)]
    );
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), after_a_second);
    news_until(&mut keeping, after_a_second, is_settled);
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

const ACTS_OF_THE_DISK_BEFORE_AN_OFFER_COUNTS: usize = 8;

fn disk_that_does_not_return(
    number_of_the_act: usize,
    (reached, goes_on): (Sender<()>, Receiver<()>),
) -> impl Disk + Send + 'static {
    let mut acts = 0;
    TroubledDisk(move |act: Act, _: &Path| {
        if act == Act::Read {
            return Ok(());
        }
        acts += 1;
        if acts == number_of_the_act {
            reached.send(()).unwrap();
            goes_on.recv().unwrap_or_default();
        }
        Ok(())
    })
}

#[test]
fn an_offer_that_was_refused_while_the_disk_hangs_is_not_found_by_the_holder_after_a_kill() {
    for has_a_device in [true, false] {
        for number_of_the_act in 1..=ACTS_OF_THE_DISK_BEFORE_AN_OFFER_COUNTS {
            let room = Room::for_the_test("killed-during-an-offer");
            let (reached, is_reached) = channel();
            let (goes_on, waits) = channel();
            let disk = disk_that_does_not_return(number_of_the_act, (reached, waits));
            let mut keeping = if has_a_device {
                holder_that_trusts_one_device(disk, room.path())
            } else {
                holder_over(disk, room.path())
            };
            let now = Instant::now();
            let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
            assert_eq!(keeping.turn(now).unwrap(), []);
            is_reached.recv_timeout(LONGEST_WAIT_FOR_THE_DISK).unwrap();
            assert_eq!(
                keeping.turn(now + Duration::from_secs(1)).unwrap(),
                [settled(number, Fate::TakenBack)]
            );
            let trust = Shelf::in_folder(room.path(), SystemDisk).read_trust();
            assert_eq!(
                trust.unwrap().as_deref(),
                has_a_device.then_some(BEFORE),
                "act {number_of_the_act}"
            );
            drop(goes_on);
        }
    }
}

#[test]
fn an_offer_that_fails_when_the_trust_before_it_was_dropped_gives_the_place_back() {
    let room = Room::for_the_test("fails-at-the-end");
    let folder_of_the_trust = room.at("trust");
    let trust_before = room.at("trust/trust.before");
    let mut was_dropped = false;
    let disk = TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Rename && path == trust_before {
            was_dropped = true;
        }
        if act == Act::Synchronise && path == folder_of_the_trust && was_dropped {
            was_dropped = false;
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    });
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let now = Instant::now();
    let number = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(number, Fate::TakenBack)]);
    assert_eq!(keeping.wakes_at(), None);
    assert_eq!(found_in(room.path()).trust, BEFORE);
}

#[test]
fn a_removal_after_an_offer_that_was_not_written_is_what_the_next_holder_finds() {
    let room = Room::for_the_test("removal-after-an-offer");
    let place_of_the_offer = room.at("trust/trust.new");
    let mut is_refused = false;
    let disk = TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Write && path == place_of_the_offer && !is_refused {
            is_refused = true;
            return Err(io::ErrorKind::StorageFull.into());
        }
        Ok(())
    });
    let mut keeping = holder_that_trusts_one_device(disk, room.path());
    let now = Instant::now();
    let offered = keeping.offer_trust(WITH_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(offered, Fate::TakenBack)]);
    let removed = keeping.take_trust_away(WITHOUT_A_DEVICE.to_vec(), now);
    let news = news_until(&mut keeping, now, is_settled);
    assert_eq!(news, [settled(removed, Fate::OnDisk)]);
    assert_eq!(found_in(room.path()).trust, WITHOUT_A_DEVICE);
}

#[test]
fn a_trust_that_the_system_refuses_to_read_is_told_as_a_failure() {
    let room = Room::for_the_test("refused-trust");
    let disk = TroubledDisk(|act: Act, _: &Path| {
        if act == Act::Read {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    });
    let failure = Shelf::in_folder(room.path(), disk)
        .read_trust()
        .unwrap_err();
    assert_eq!(failure.kind(), io::ErrorKind::PermissionDenied);
    let trust = Shelf::in_folder(room.path(), SystemDisk).read_trust();
    assert_eq!(trust.unwrap(), None);
}
