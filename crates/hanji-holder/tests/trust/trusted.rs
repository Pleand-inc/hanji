#![cfg(test)]

use std::collections::BTreeMap;

use hanji_protocol::trust::DeviceIdentity;

use crate::world::World;

#[derive(PartialEq, Eq, Debug)]
pub struct Trusted {
    pub is_open: Option<bool>,
    pub let_in: Option<Vec<DeviceIdentity>>,
    pub records: BTreeMap<bool, Vec<u8>>,
}

pub fn trusted_by_the_holder_of(world: &World) -> Trusted {
    let mut app = world.app();
    app.person_of_the_computer();
    app.number();
    app.waits_for("what the holder trusts", |told| {
        told.is_open.is_some() && told.let_in.is_some()
    });
    Trusted {
        is_open: app.told.is_open,
        let_in: app.told.let_in,
        records: app.told.records,
    }
}
