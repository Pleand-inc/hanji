#![cfg(test)]

use std::time::Duration;

use hanji_protocol::trust::DeviceIdentity;

use crate::device::Device;
use crate::visited::Visited;
use crate::world::World;

#[test]
fn an_app_that_sent_nothing_for_10_minutes_is_told_of_a_device_that_attaches() {
    let mut world = World::named("quiet-app");
    let mut quiet = world.app();
    world.time_passes(Duration::from_mins(10));
    let laptop = Device::named("집 맥북", 166);
    let mut visited = Visited::in_the_world_of_an_app(world, &[&laptop]);
    let mut visit = visited.is_asked_by(&laptop).opened();
    visit.is_greeted(&mut visited.relay);
    let attached = vec![DeviceIdentity(*laptop.id().bytes())];
    quiet.waits_for("a device that is attached", |told| {
        told.attached.as_ref() == Some(&attached)
    });
}
