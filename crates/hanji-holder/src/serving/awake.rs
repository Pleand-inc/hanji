use super::connection::Origin;
use super::engine::Engine;
use super::holder::Holder;
use super::keeping_awake::not_kept_awake_for;

pub use super::keeping_awake::Awake;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Want {
    ADeviceIsAttached,
    ItIsOpenToOtherDevices,
}

impl<E: Engine> Holder<E> {
    pub fn is_open_to_other_devices(&mut self, is_open: bool) {
        self.keeps_awake(Want::ItIsOpenToOtherDevices, is_open);
    }

    pub(super) fn keeps_awake(&mut self, want: Want, holds: bool) {
        if let Err(cause) = self.awake.is_kept(want, holds) {
            self.log.write(not_kept_awake_for(&cause));
        }
    }

    pub(super) fn another_device_may_be_attached(&mut self) {
        let is_attached = self.connections.values().any(|connection| {
            connection.is_attached() && connection.origin == Origin::AnotherDevice
        });
        self.keeps_awake(Want::ADeviceIsAttached, is_attached);
    }
}
