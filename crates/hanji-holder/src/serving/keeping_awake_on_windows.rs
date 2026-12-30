use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::time::{Duration, Instant};

use keepawake::{Builder, KeepAwake};
use windows::System::Power::{PowerManager, PowerSupplyStatus};

use super::awake::Want;
use super::engine::Engine;
use super::holder::Holder;
use crate::log::Event;

const PAUSE_BETWEEN_TWO_LOOKS_AT_THE_POWER: Duration = Duration::from_secs(10);

#[derive(Default)]
enum Hold {
    #[default]
    Nothing,
    Awake {
        _until_it_is_dropped: KeepAwake,
    },
    WasRefused,
}

#[derive(Default)]
pub struct Awake {
    wants: BTreeSet<Want>,
    hold: Hold,
    looks_at_the_power_at: Option<Instant>,
}

impl fmt::Debug for Awake {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Awake")
            .field("wants", &self.wants)
            .finish_non_exhaustive()
    }
}

pub fn not_kept_awake_for(cause: &io::Error) -> Event {
    Event::NotKeptAwake {
        error: cause.into(),
    }
}

fn runs_on_its_power_adapter() -> io::Result<bool> {
    Ok(PowerManager::PowerSupplyStatus()? != PowerSupplyStatus::NotPresent)
}

fn has_to_stay_awake(
    wants: &BTreeSet<Want>,
    runs_on_its_power_adapter: impl FnOnce() -> io::Result<bool>,
) -> io::Result<bool> {
    if wants.contains(&Want::ADeviceIsAttached) {
        return Ok(true);
    }
    if wants.contains(&Want::ItIsOpenToOtherDevices) {
        return runs_on_its_power_adapter();
    }
    Ok(false)
}

impl Awake {
    fn hold_as_wanted(
        &self,
        runs_on_its_power_adapter: impl FnOnce() -> io::Result<bool>,
    ) -> io::Result<Option<Hold>> {
        let has_to = has_to_stay_awake(&self.wants, runs_on_its_power_adapter)?;
        match (&self.hold, has_to) {
            (Hold::Nothing, false) | (Hold::Awake { .. }, true) => Ok(None),
            (Hold::Awake { .. } | Hold::WasRefused, false) => Ok(Some(Hold::Nothing)),
            (Hold::Nothing | Hold::WasRefused, true) => Builder::default()
                .idle(true)
                .create()
                .map(|awake| {
                    Some(Hold::Awake {
                        _until_it_is_dropped: awake,
                    })
                })
                .map_err(io::Error::other),
        }
    }

    fn follow_the_wants(
        &mut self,
        runs_on_its_power_adapter: impl FnOnce() -> io::Result<bool>,
    ) -> io::Result<()> {
        match self.hold_as_wanted(runs_on_its_power_adapter) {
            Ok(None) => Ok(()),
            Ok(Some(hold)) => {
                self.hold = hold;
                Ok(())
            }
            Err(cause) => {
                let was_refused_before = matches!(self.hold, Hold::WasRefused);
                self.hold = Hold::WasRefused;
                if was_refused_before {
                    Ok(())
                } else {
                    Err(cause)
                }
            }
        }
    }

    pub fn is_kept(&mut self, want: Want, holds: bool) -> io::Result<()> {
        let is_new = if holds {
            self.wants.insert(want)
        } else {
            self.wants.remove(&want)
        };
        if is_new {
            self.follow_the_wants(runs_on_its_power_adapter)
        } else {
            Ok(())
        }
    }

    pub const fn looks_at_the_power_at(&self) -> Option<Instant> {
        self.looks_at_the_power_at
    }

    fn look_at_the_power(
        &mut self,
        now: Instant,
        runs_on_its_power_adapter: impl FnOnce() -> io::Result<bool>,
    ) -> io::Result<()> {
        if !self.wants.contains(&Want::ItIsOpenToOtherDevices) {
            self.looks_at_the_power_at = None;
            return Ok(());
        }
        if self.looks_at_the_power_at.is_some_and(|look| look > now) {
            return Ok(());
        }
        self.looks_at_the_power_at = Some(now + PAUSE_BETWEEN_TWO_LOOKS_AT_THE_POWER);
        self.follow_the_wants(runs_on_its_power_adapter)
    }

    pub fn let_everything_go(&mut self) {
        *self = Self::default();
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn look_at_the_power(&mut self) {
        if let Err(cause) = self
            .awake
            .look_at_the_power(self.now, runs_on_its_power_adapter)
        {
            self.log.write(not_kept_awake_for(&cause));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::io;
    use std::time::{Duration, Instant};

    use super::{Awake, Hold, Want, has_to_stay_awake};

    fn stays_awake(wants: &[Want], runs_on_its_power_adapter: bool) -> bool {
        let wants = wants.iter().copied().collect::<BTreeSet<_>>();
        has_to_stay_awake(&wants, || Ok(runs_on_its_power_adapter)).unwrap()
    }

    #[test]
    fn a_device_that_is_attached_keeps_it_awake_on_its_battery_too() {
        assert!(stays_awake(&[Want::ADeviceIsAttached], false));
    }

    #[test]
    fn being_open_to_other_devices_keeps_it_awake_on_its_power_adapter_alone() {
        assert!(stays_awake(&[Want::ItIsOpenToOtherDevices], true));
        assert!(!stays_awake(&[Want::ItIsOpenToOtherDevices], false));
    }

    #[test]
    fn nothing_keeps_it_awake_when_nobody_wants_it() {
        assert!(!stays_awake(&[], true));
    }

    #[test]
    fn a_refusal_is_told_once_and_the_next_look_tries_again() {
        let began = Instant::now();
        let mut awake = Awake::default();
        awake.wants.insert(Want::ItIsOpenToOtherDevices);
        let refuses = || Err(io::ErrorKind::PermissionDenied.into());
        awake.look_at_the_power(began, refuses).unwrap_err();
        let second_look = began + Duration::from_secs(10);
        awake.look_at_the_power(second_look, refuses).unwrap();
        assert!(matches!(awake.hold, Hold::WasRefused));
        let third_look = began + Duration::from_secs(20);
        awake.look_at_the_power(third_look, || Ok(true)).unwrap();
        assert!(matches!(awake.hold, Hold::Awake { .. }));
    }

    #[test]
    fn an_open_computer_follows_its_power_adapter_within_ten_seconds() {
        let began = Instant::now();
        let mut awake = Awake::default();
        awake.wants.insert(Want::ItIsOpenToOtherDevices);
        for (seconds, is_on_its_adapter, stays_awake) in [
            (0, true, true),
            (9, false, true),
            (10, false, false),
            (20, true, true),
        ] {
            let now = began + Duration::from_secs(seconds);
            awake
                .look_at_the_power(now, || Ok(is_on_its_adapter))
                .unwrap();
            assert_eq!(
                matches!(awake.hold, Hold::Awake { .. }),
                stays_awake,
                "{seconds} s"
            );
            assert!(
                awake
                    .looks_at_the_power_at()
                    .is_some_and(|look| look <= now + Duration::from_secs(10))
            );
        }
    }
}
