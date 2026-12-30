use super::connection::Origin;
use super::engine::Engine;
use super::holder::Holder;
use super::keeping_awake::not_kept_awake_for;
#[cfg(windows)]
use crate::log::Event;

pub use super::keeping_awake::Awake;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Want {
    ADeviceIsAttached,
    ItIsOpenToOtherDevices,
}

impl<E: Engine> Holder<E> {
    pub fn is_open_to_other_devices(&mut self, is_open: bool) {
        self.keeps_awake(Want::ItIsOpenToOtherDevices, is_open);
        #[cfg(windows)]
        self.starts_at_the_sign_in(is_open);
    }

    #[cfg(windows)]
    fn starts_at_the_sign_in(&mut self, wanted: bool) {
        let Some(start) = &self.start_at_the_sign_in else {
            return;
        };
        if let Err(cause) = start.is_wanted(wanted) {
            self.log.write(Event::RequestFailed {
                result: "start-at-the-sign-in-not-changed",
                error: cause.of_the_system().map(Into::into),
            });
        }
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
