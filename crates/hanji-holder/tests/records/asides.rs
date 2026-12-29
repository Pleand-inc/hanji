#![cfg(test)]

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use hanji_holder::records::{Fate, Keeping, Kept, News, Opening, Records, Standing, SystemDisk};
#[cfg(unix)]
use hanji_holder::records::{Shelf, Unreadable};

use crate::disks::{Act, TroubledDisk};
use crate::holder::{found_in, holder_over, news_until, records_of, records_with_everything, tab};
use crate::room::Room;
#[cfg(unix)]
use crate::room::set_mode;

const RECORDS: &str = "records.json";
const NUMBER: &str = "highest-tab-number";
const FIRST_ASIDE: &str = "records-set-aside-1.json";
const SECOND_ASIDE: &str = "records-set-aside-2.json";

fn save(folder: &Path, records: Records) {
    let mut keeping = holder_over(SystemDisk, folder);
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(records, now);
    news_until(&mut keeping, now, |news| {
        matches!(
            news,
            News::Settled {
                fate: Fate::OnDisk,
                ..
            }
        )
    });
}

fn assert_it_is_set_aside_with_its_bytes(folder: &Path, bytes: &[u8]) -> Opening {
    fs::write(folder.join(RECORDS), bytes).unwrap();
    let opening = found_in(folder);
    assert_eq!(opening.records.tabs, []);
    assert_eq!(opening.tabs_stand, Standing::Saved);
    assert_eq!(opening.set_aside.as_deref(), Some(FIRST_ASIDE));
    assert_eq!(fs::read(folder.join(FIRST_ASIDE)).unwrap(), bytes);
    assert!(!folder.join(RECORDS).exists());
    opening
}

#[test]
fn a_folder_without_records_begins_without_tabs() {
    let room = Room::for_the_test("no-records");
    let opening = found_in(&room.at("hanji"));
    assert_eq!(opening.records, Records::default());
    assert_eq!(opening.set_aside, None);
    assert_eq!(opening.tabs_stand, Standing::Saved);
}

#[test]
fn records_that_are_cut_in_the_middle_are_set_aside() {
    let room = Room::for_the_test("cut-records");
    save(room.path(), records_with_everything());
    let whole = fs::read(room.at(RECORDS)).unwrap();
    assert_it_is_set_aside_with_its_bytes(room.path(), &whole[..whole.len() / 2]);
}

#[test]
fn records_with_the_form_of_a_later_version_are_set_aside() {
    let room = Room::for_the_test("later-form");
    save(room.path(), records_with_everything());
    let later = fs::read_to_string(room.at(RECORDS))
        .unwrap()
        .replace("\"form\": 1", "\"form\": 2");
    assert!(later.contains("\"form\": 2"));
    assert_it_is_set_aside_with_its_bytes(room.path(), later.as_bytes());
}

#[cfg(unix)]
#[test]
fn the_reason_for_which_records_are_not_read_is_told() {
    let room = Room::for_the_test("reasons");
    let why = |bytes: &str, mode| {
        fs::write(room.at(RECORDS), bytes).unwrap();
        set_mode(&room.at(RECORDS), mode);
        let found = Shelf::in_folder(room.path(), SystemDisk).read_records();
        found.damage.unwrap().why
    };
    assert!(matches!(why("{", 0o600), Unreadable::NotRecords(_)));
    assert!(matches!(
        why("{\"form\": 1}", 0o600),
        Unreadable::NotRecords(_)
    ));
    assert!(matches!(
        why("{\"form\": 2}", 0o600),
        Unreadable::OfAnotherForm(2)
    ));
    assert!(matches!(why("{}", 0o000), Unreadable::Refused(_)));
}

#[test]
fn a_new_tab_after_damaged_records_gets_no_number_of_before() {
    let room = Room::for_the_test("number-after-damage");
    save(room.path(), records_of(vec![tab(4, "a"), tab(7, "b")]));
    save(room.path(), records_of(vec![tab(4, "a")]));
    let opening = assert_it_is_set_aside_with_its_bytes(room.path(), b"{");
    assert_eq!(opening.records.highest_tab_number, 7);
}

#[test]
fn the_records_give_the_highest_number_when_its_own_file_is_gone() {
    let room = Room::for_the_test("number-file-gone");
    save(room.path(), records_with_everything());
    fs::remove_file(room.at(NUMBER)).unwrap();
    assert_eq!(found_in(room.path()).records.highest_tab_number, 9);
}

#[cfg(unix)]
#[test]
fn records_that_the_system_refuses_to_read_are_set_aside_and_kept() {
    let room = Room::for_the_test("refused-records");
    save(room.path(), records_with_everything());
    let bytes = fs::read(room.at(RECORDS)).unwrap();
    set_mode(&room.at(RECORDS), 0o000);
    let opening = found_in(room.path());
    assert_eq!(opening.set_aside.as_deref(), Some(FIRST_ASIDE));
    save(room.path(), records_of(vec![tab(10, "new")]));
    set_mode(&room.at(FIRST_ASIDE), 0o600);
    assert_eq!(fs::read(room.at(FIRST_ASIDE)).unwrap(), bytes);
}

#[test]
fn a_file_that_was_set_aside_before_keeps_its_name_and_its_bytes() {
    let room = Room::for_the_test("two-asides");
    fs::write(room.at(FIRST_ASIDE), "of an earlier holder").unwrap();
    fs::write(room.at(RECORDS), "damaged").unwrap();
    assert_eq!(
        found_in(room.path()).set_aside.as_deref(),
        Some(SECOND_ASIDE)
    );
    assert_eq!(
        fs::read_to_string(room.at(FIRST_ASIDE)).unwrap(),
        "of an earlier holder"
    );
    assert_eq!(
        fs::read_to_string(room.at(SECOND_ASIDE)).unwrap(),
        "damaged"
    );
}

#[test]
fn the_name_is_told_until_the_holder_ends() {
    let room = Room::for_the_test("told-aside");
    fs::write(room.at(RECORDS), "damaged").unwrap();
    let mut keeping = holder_over(SystemDisk, room.path());
    let now = Instant::now();
    keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), now);
    news_until(&mut keeping, now, |news| {
        matches!(news, News::Settled { .. })
    });
    keeping.turn(now + Duration::from_mins(10)).unwrap();
    assert_eq!(keeping.set_aside(), Some(FIRST_ASIDE));
    assert_eq!(keeping.standing_of(Kept::Tabs), Standing::Saved);
}

#[test]
fn records_that_can_be_neither_read_nor_renamed_are_not_written_over_until_they_can() {
    let room = Room::for_the_test("stuck-records");
    fs::write(room.at(RECORDS), "damaged").unwrap();
    fs::write(room.at("stuck"), "").unwrap();
    let (records, stuck) = (room.at(RECORDS), room.at("stuck"));
    let disk = TroubledDisk(move |act: Act, path: &Path| {
        if act == Act::Rename && path == records && stuck.exists() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    });
    let mut keeping = holder_over(disk, room.path());
    assert_eq!(keeping.standing_of(Kept::Tabs), Standing::NotSaved);
    assert_eq!(keeping.set_aside(), None);

    let begun = Instant::now();
    let number = keeping.change_tabs_before_an_answer(records_of(vec![tab(1, "a")]), begun);
    let news = keeping.turn(begun).unwrap();
    assert!(news.contains(&News::Settled {
        kept: Kept::Tabs,
        number,
        fate: Fate::NotSaved
    }));
    news_until_the_try_failed(&mut keeping, begun);
    assert_eq!(fs::read_to_string(room.at(RECORDS)).unwrap(), "damaged");

    fs::remove_file(room.at("stuck")).unwrap();
    let news = news_until(&mut keeping, begun + Duration::from_secs(10), |news| {
        matches!(news, News::Stands { .. })
    });
    assert!(news.contains(&News::SetAside(FIRST_ASIDE.to_owned())));
    assert_eq!(keeping.standing_of(Kept::Tabs), Standing::Saved);
    assert_eq!(fs::read_to_string(room.at(FIRST_ASIDE)).unwrap(), "damaged");
    assert_eq!(found_in(room.path()).records.tabs, [tab(1, "a")]);
}

fn news_until_the_try_failed(keeping: &mut Keeping, begun: Instant) {
    let waited_from = Instant::now();
    while keeping.wakes_at() != Some(begun + Duration::from_secs(10)) {
        assert!(waited_from.elapsed() < Duration::from_secs(20));
        assert_eq!(keeping.turn(begun).unwrap(), []);
    }
}
