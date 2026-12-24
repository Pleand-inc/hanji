#![cfg(test)]

use std::fs;
use std::time::Duration;

use hanji_protocol::trust::StandingOfARelay;
use hanji_trust::GroupKind;

use crate::device::Device;
use crate::trusted::trusted_by_the_holder_of;
use crate::visited::Visited;
use crate::world::World;

const NOT_ADMITTED: &str = "group not admitted";
const LONGEST_WAIT_BEFORE_AN_ATTEMPT: Duration = Duration::from_mins(1);

fn record_on_the_disk(world: &World) -> Vec<Vec<u8>> {
    let mut files = fs::read_dir(world.plan.folder.join("trust"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .collect::<Vec<_>>();
    files.sort_unstable();
    files
        .iter()
        .map(|file| fs::read(file).unwrap_or_default())
        .collect()
}

#[test]
fn a_group_that_the_relay_no_longer_takes_keeps_its_record_on_the_computer() {
    let laptop = Device::named("집 맥북", 184);
    let mut visited = Visited::by_the_personal_group_of("no-longer-listed", &[&laptop]);
    visited.is_asked_by(&laptop).opened();
    let before = (
        trusted_by_the_holder_of(&visited.world),
        record_on_the_disk(&visited.world),
    );
    assert!(before.0.records.values().any(|record| !record.is_empty()));
    visited.relay.closes_with(NOT_ADMITTED);
    let is_refused = StandingOfARelay::Refused(NOT_ADMITTED.to_owned());
    for _ in 0..2 {
        visited.app.waits_for("a refusal of the relay", |told| {
            told.relays.get(&true) == Some(&is_refused)
        });
        let after = (
            trusted_by_the_holder_of(&visited.world),
            record_on_the_disk(&visited.world),
        );
        assert_eq!(after, before);
        visited.world.time_passes(LONGEST_WAIT_BEFORE_AN_ATTEMPT);
        visited.world.relay.next_guest().closes_with(NOT_ADMITTED);
    }
    let of_a_device = visited.app.record(GroupKind::Personal);
    assert!(of_a_device.unwrap().card_of(laptop.id()).is_some());
}
