use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_protocol::frame::message_at_the_start;
use hanji_protocol::trust::{ActNumber, DeviceIdentity, FromApp, OwnKeys as ToldOfTheKeys, ToApp};
use hanji_system::{Aside, Endpoint, Interests, Ready};
use hanji_trust::bytes::Unreadable;
use hanji_trust::{DeviceId, Trust, statements_in};

use super::apps::{App, AppNumber, Given, Topic};
use super::deciding::Offered;
use super::engine::Engine;
use super::holder::Holder;
use super::reach::{Clocks, Reach, WayToARelay};
use super::setting_up::{Looked, Made};
use super::trust_in_force::Source;
use crate::log::{Event, Log};
use crate::records::ChangeNumber;
use crate::trusting::{Access, OnDisk, OwnKeys, Removals, access_log_beside, keys_in};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kept {
    Open,
    Closed,
}

#[derive(Debug)]
pub enum WaitsFor {
    TheKeys(Aside<Looked>),
    NewKeys {
        asked_by: AppNumber,
        made: Aside<Made>,
    },
    TheDisk {
        asked_by: AppNumber,
        change: ChangeNumber,
        offered: Option<Box<Offered>>,
    },
}

#[derive(Debug, Default)]
pub struct Acts {
    pub apps: BTreeMap<AppNumber, App>,
    pub apps_made: u64,
    pub waits: Option<WaitsFor>,
    pub reach: Option<Reach>,
    pub way: Option<WayToARelay>,
    pub file_of_the_keys: PathBuf,
    pub on_disk: Vec<u8>,
    pub own: Option<OwnKeys>,
    pub told_of_the_keys: ToldOfTheKeys,
    pub trust: Option<Trust>,
    pub removals: Removals,
    pub is_changed_since_the_offer: bool,
    pub access: Option<Access>,
    pub attached: Vec<DeviceIdentity>,
}

impl Acts {
    pub fn of_this_computer(
        (folder, file_of_the_log): (&Path, &Path),
        on_disk: Vec<u8>,
        log: &mut Log,
    ) -> Self {
        let access = Access::begin(access_log_beside(file_of_the_log))
            .inspect_err(|cause: &io::Error| {
                log.write(Event::RequestFailed {
                    result: "log-of-access-not-started",
                    error: Some(cause.into()),
                });
            })
            .ok();
        Self {
            file_of_the_keys: keys_in(folder),
            on_disk,
            access,
            ..Self::default()
        }
    }

    fn clocks(&self) -> Clocks {
        self.reach
            .as_ref()
            .map_or_else(Clocks::default, |reach| reach.clocks)
    }

    pub fn seconds(&self) -> u64 {
        (self.clocks().seconds_since_1970)()
    }

    pub fn milliseconds(&self) -> u64 {
        (self.clocks().milliseconds)()
    }

    pub fn bytes_of(&self, trust: &Trust) -> Result<Vec<u8>, Unreadable> {
        let mut removals = self.removals.clone();
        removals.follow(trust);
        OnDisk {
            files: trust.files(),
            removals,
        }
        .to_bytes()
    }

    pub fn tell(&mut self, topic: Topic) {
        for app in self.apps.values_mut() {
            app.untold.insert(topic);
        }
    }

    pub fn gather(&self, interests: &mut Interests) {
        match &self.waits {
            Some(WaitsFor::TheKeys(looked)) => interests.wait_to_read(looked),
            Some(WaitsFor::NewKeys { made, .. }) => interests.wait_to_read(made),
            Some(WaitsFor::TheDisk { .. }) | None => {}
        }
        if let Some(access) = &self.access {
            interests.wait_to_read(access);
        }
        for app in self.apps.values() {
            if app.may_be_heard() {
                interests.wait_to_read(&app.line);
            }
            if app.has_something_to_say() {
                interests.wait_to_write(&app.line);
            }
        }
    }

    pub fn longest_wait(&self, now: Instant) -> Option<Duration> {
        let an_app_may_go_on =
            self.waits.is_none() && self.apps.values().any(|app| app.has_unheard);
        if an_app_may_go_on {
            return Some(Duration::ZERO);
        }
        self.apps
            .values()
            .filter_map(|app| app.line.is_given_up_at())
            .chain(self.access.as_ref().and_then(Access::wakes_at))
            .min()
            .map(|moment| moment.saturating_duration_since(now))
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn let_apps_in(&mut self, ready: &Ready) {
        if ready.reads(&self.door_for_acts) || self.door_for_acts.rests_until().is_some() {
            let entered = self.door_for_acts.let_in(self.now);
            for endpoint in self.endpoints_of(entered) {
                self.app_connected(endpoint);
            }
        }
    }

    pub(super) fn close_the_door_for_apps(&self) {
        self.door_for_acts.close();
    }

    pub(super) fn wakes_for_the_door_for_apps_at(&self) -> Option<Instant> {
        self.door_for_acts.rests_until()
    }

    pub(super) fn gather_the_reach(&self, interests: &mut Interests) {
        if self.door_for_acts.rests_until().is_none() && !self.lets_nobody_in() {
            interests.wait_to_read(&self.door_for_acts);
        }
        self.acts.gather(interests);
        self.channels.gather(interests);
    }

    pub(super) fn trust_on_disk_stands_otherwise(&mut self) {
        self.acts.tell(Topic::TrustOnDisk);
    }

    fn app_connected(&mut self, endpoint: Endpoint) {
        if self.acts.apps.len() >= self.limits.connections_for_acts {
            self.log.write(Event::LimitReached {
                limit: "connections-for-acts",
            });
            return;
        }
        self.acts.apps_made += 1;
        self.acts
            .apps
            .insert(AppNumber(self.acts.apps_made), App::over(endpoint));
    }

    pub(super) fn hear_the_acts(&mut self, ready: &Ready) {
        self.hear_of_the_keys();
        self.hear_of_the_log_of_access();
        for number in self.acts.apps.keys().copied().collect::<Vec<_>>() {
            self.hear_the_app(number, ready);
        }
    }

    fn hear_of_the_log_of_access(&mut self) {
        let now = self.now;
        let has_changed = self.acts.access.as_mut().is_some_and(|access| {
            access.time_passes(now);
            access.hear()
        });
        if has_changed {
            self.acts.tell(Topic::LogOfAccess);
        }
    }

    fn hear_the_app(&mut self, number: AppNumber, ready: &Ready) {
        if let Some(app) = self.acts.apps.get_mut(&number)
            && ready.reads(&app.line)
        {
            app.line.receive();
            app.has_unheard = true;
        }
        let kept = self.take_from_the_app(number);
        self.tell_the_app(number);
        let is_gone = self
            .acts
            .apps
            .get(&number)
            .is_some_and(|app| app.is_gone(self.now));
        if kept == Kept::Closed || is_gone {
            self.acts.apps.remove(&number);
        }
    }

    fn take_from_the_app(&mut self, number: AppNumber) -> Kept {
        while self.acts.waits.is_none() {
            let Some(app) = self.acts.apps.get_mut(&number) else {
                return Kept::Closed;
            };
            let mut came = app.line.hand_out_what_came();
            let read = message_at_the_start(&came).and_then(|found| {
                found
                    .map(|(message, rest)| {
                        FromApp::read(message).map(|message| (message, rest.len()))
                    })
                    .transpose()
            });
            match read {
                Ok(None) => {
                    app.has_unheard = false;
                    app.line.keep_for_later(came);
                    return Kept::Open;
                }
                Ok(Some((message, left))) => {
                    came.drain(..came.len().saturating_sub(left));
                    app.line.keep_for_later(came);
                    if self.act_on_trust(number, message) == Kept::Closed {
                        return Kept::Closed;
                    }
                }
                Err(_) => return Kept::Closed,
            }
        }
        Kept::Open
    }

    fn act_on_trust(&mut self, from: AppNumber, message: FromApp) -> Kept {
        match message {
            FromApp::RequestForANumber => self.give_a_number(from),
            FromApp::Act(act) => self.take_an_act(from, &act),
            FromApp::Pairing(pairing) => {
                self.log_the_pairing(&pairing);
                Kept::Open
            }
            FromApp::SetUp(asked) => {
                self.set_up(from, asked);
                Kept::Open
            }
            FromApp::StatementsOfAMember(given) => {
                let member = DeviceId::from_bytes(given.member.0);
                self.take_statements(statements_in(&given.statements), Source::OurApp(member));
                Kept::Open
            }
            FromApp::ConnectAgain => {
                self.connects_again();
                Kept::Open
            }
            FromApp::ChangeOfTheComputer(change) => {
                self.the_computer_changed(change);
                Kept::Open
            }
            FromApp::Relay(named) => {
                self.is_told_the_relay(named);
                Kept::Open
            }
        }
    }

    fn give_a_number(&mut self, to: AppNumber) -> Kept {
        let drawn = Given::draw(self.now, self.acts.milliseconds());
        if let (Ok(given), Some(app)) = (drawn, self.acts.apps.get_mut(&to)) {
            app.given = Some(given);
            let number = ActNumber(*given.number().bytes());
            self.answer_the_app(to, &ToApp::NumberForAnAct(number));
            Kept::Open
        } else {
            self.log.write(Event::RequestFailed {
                result: "number-not-drawn",
                error: None,
            });
            Kept::Closed
        }
    }
}
