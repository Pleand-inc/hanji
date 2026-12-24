#![cfg(test)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use hanji_protocol::trust::DeviceIdentity;

use crate::device::Device;
use crate::visited::Visited;
use crate::world::{World, wait_until};

const PROGRAM_IN_PLACE_OF_CAFFEINATE: &str = "#!/bin/sh
trap 'echo \"$1 ended\" >> \"${0%/*}/kept\"; exit 0' TERM
echo \"$1 began\" >> \"${0%/*}/kept\"
while kill -0 \"$3\" 2>/dev/null; do sleep 0.02; done
";
const SILENCE_THAT_IS_A_CUT: Duration = Duration::from_secs(45);

fn wait_for_the_keeper(world: &World, line: &str) {
    let kept = world.base.join("kept");
    wait_until(line, || {
        fs::read_to_string(&kept).is_ok_and(|text| text.contains(line))
    });
}

#[test]
fn the_mac_may_sleep_a_second_after_the_channel_of_a_vanished_device_counts_as_cut() {
    let mut world = World::planned("vanished");
    fs::write(&world.plan.caffeinate, PROGRAM_IN_PLACE_OF_CAFFEINATE).unwrap();
    fs::set_permissions(&world.plan.caffeinate, Permissions::from_mode(0o755)).unwrap();
    world.start();
    let laptop = Device::named("집 맥북", 165);
    let mut visited = Visited::in_the_world_of_an_app(world, &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    let attached = vec![DeviceIdentity(*laptop.id().bytes())];
    visited.app.waits_for("a device that is attached", |told| {
        told.attached.as_ref() == Some(&attached)
    });
    wait_for_the_keeper(&visited.world, "-i began");
    visited.world.time_passes(SILENCE_THAT_IS_A_CUT);
    visited.app.waits_for("a device that is gone", |told| {
        told.attached.as_ref().is_some_and(Vec::is_empty)
    });
    let gone = Instant::now();
    wait_for_the_keeper(&visited.world, "-i ended");
    assert!(gone.elapsed() < Duration::from_secs(1));
}
