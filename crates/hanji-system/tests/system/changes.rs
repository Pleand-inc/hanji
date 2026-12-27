use std::fs;
use std::time::{Duration, SystemTime};

use hanji_system::files::changed_after;

use crate::room::Room;

const AN_HOUR: Duration = Duration::from_hours(1);

#[test]
fn a_file_tells_whether_it_changed_after_a_time() {
    let room = Room::for_the_test("changes");
    let file = room.at("file");
    fs::write(&file, "").unwrap();
    assert!(changed_after(&file, SystemTime::now() - AN_HOUR));
    assert!(!changed_after(&file, SystemTime::now() + AN_HOUR));
    assert!(!changed_after(&room.at("missing"), SystemTime::UNIX_EPOCH));
}
