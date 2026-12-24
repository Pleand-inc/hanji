#![cfg(test)]

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use crate::desk::{Desk, opening};
use crate::plan::RECORDS_ARE_NOT_READ;
use crate::world::World;

const LONGER_THAN_A_START_TAKES: Duration = Duration::from_secs(5);
const PAUSE: Duration = Duration::from_millis(20);

#[test]
fn a_holder_takes_no_viewer_and_writes_nothing_until_the_disk_gave_it_the_records() {
    let mut world = World::planned("unread-records");
    fs::write(world.base.join(".zshrc"), "").unwrap();
    world.start();
    let number = Desk::at_the_computer(&world)
        .opens(opening("exec cat"))
        .number;
    world.kill();
    let records = world.plan.folder.join("records.json");
    let before = fs::read(&records).unwrap();
    fs::write(world.base.join(RECORDS_ARE_NOT_READ), "").unwrap();
    world.begins_to_start();
    let began = Instant::now();
    while began.elapsed() < LONGER_THAN_A_START_TAKES {
        assert!(!world.listens());
        thread::sleep(PAUSE);
    }
    assert_eq!(fs::read(&records).unwrap(), before);
    world.holds_no_longer(RECORDS_ARE_NOT_READ);
    world.waits_until_it_listens();
    let tabs = Desk::at_the_computer(&world).tabs.unwrap();
    let numbers = tabs.iter().map(|tab| tab.number).collect::<Vec<_>>();
    assert_eq!(numbers, [number]);
}
