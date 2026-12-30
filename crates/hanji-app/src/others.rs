pub mod acting;
pub mod adding;
pub mod call;
mod connecting;
pub mod held;
pub mod joining;
pub mod kept_pairings;
pub mod known_trust;
mod named_relay;
mod needed_relay;
pub mod news;
pub mod pages;
mod pages_of_a_device;
mod pages_of_a_pairing;
mod pairing;
pub mod panel;
pub mod placed_panel;
mod placing;
pub mod press;
mod pressing;
pub mod refused_groups;
pub mod room;
pub mod signer;
pub mod texts;
pub mod time_of_day;
pub mod trust_line;
pub mod way;
pub mod why_not;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hanji_channel::Code;
use hanji_holder::carrier::{LONGEST_TIME_BETWEEN_TWO_LOOKS, NetworkWatch, Sleeps};
use hanji_holder::enclave::{self, Enclave};
use hanji_holder::serving::{Clocks, NoWay, Reach, WayToARelay};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::{
    AnswerToSettingUp, ChangeOfTheComputer, FromApp, LogOfAccess, OpenRemoval, OwnKeys, ToApp,
    TrustOnDisk,
};
use hanji_system::{Interests, time_awake};
use hanji_trust::{DeviceId, GroupId, GroupKind, NewerVersion, Record, Statement};

use crate::notices::LastingState;
use crate::others::acting::{Acting, Done, NotDone};
use crate::others::adding::Adding;
use crate::others::held::Held;
use crate::others::joining::Entering;
use crate::others::kept_pairings::KeptPairings;
use crate::others::known_trust::{KnownTrust, device_of};
use crate::others::named_relay::Telling;
use crate::others::news::{HeldNumber, News};
use crate::others::pages::Page;
use crate::others::signer::{NoSigner, Signer};
use crate::others::texts::{as_the_topic, spoken_name};
use crate::others::time_of_day::time_of_day;
use crate::others::trust_line::{Heard, TrustLine};
use crate::others::way::Way;

#[derive(Clone, PartialEq, Eq, Debug)]
enum Doing {
    Founds,
    Approves(DeviceId, String),
    Joins {
        turns_off: bool,
        group: String,
        approving: String,
    },
    Removes(GroupKind, DeviceId),
    ChangesTheOrganization,
    Changes,
}

enum AfterTheSetUp {
    Nothing,
    Founds(GroupKind, String),
    Enters(Code),
}

pub struct Others {
    folder: PathBuf,
    name_of_this_computer: String,
    enclave: Enclave,
    clocks: Clocks,
    way_to: fn(&RelayHost) -> Result<WayToARelay, NoWay>,
    relay: Option<RelayHost>,
    way: Option<WayToARelay>,
    telling: Telling,
    version_of_the_holder: Option<u16>,
    now: Instant,
    line: TrustLine,
    trust: KnownTrust,
    records: BTreeMap<GroupId, Record>,
    signer: Option<Signer>,
    acting: Acting,
    doing: Option<Doing>,
    is_not_saved: bool,
    group_with_an_untold_change: Option<GroupId>,
    after_the_set_up: Option<AfterTheSetUp>,
    has_no_secure_enclave: bool,
    ways: BTreeMap<GroupId, Way>,
    groups_not_admitted: BTreeSet<GroupId>,
    held: BTreeMap<HeldNumber, Held>,
    last_number: u32,
    adding: Option<Adding>,
    kept_pairings: KeptPairings,
    code_holds_until: String,
    next_code_at: String,
    removed_everywhere: Vec<String>,
    entering: Option<Entering>,
    network: Option<NetworkWatch>,
    sleeps: Sleeps,
    page: Option<Page>,
    scrolled: f32,
    news: Vec<News>,
}

fn awake_at(now: Instant) -> Duration {
    time_awake() + now.saturating_duration_since(Instant::now())
}

impl std::fmt::Debug for Others {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Others")
            .field("folder", &self.folder)
            .field("held", &self.held)
            .field("page", &self.page)
            .finish_non_exhaustive()
    }
}

impl Others {
    #[must_use]
    pub fn of(
        (folder, name_of_this_computer): (&Path, String),
        (reach, network): (Reach, Option<NetworkWatch>),
        now: Instant,
    ) -> Self {
        let Reach {
            enclave,
            clocks,
            way_to,
        } = reach;
        let seconds = (clocks.seconds_since_1970)();
        let milliseconds = (clocks.milliseconds)();
        let kept_pairings = KeptPairings::in_the_folder(folder, seconds);
        Self {
            folder: folder.to_owned(),
            name_of_this_computer,
            enclave,
            clocks,
            way_to,
            relay: None,
            way: None,
            telling: Telling::NotDue,
            version_of_the_holder: None,
            now,
            line: TrustLine::in_the_folder(folder, now),
            trust: KnownTrust::default(),
            records: BTreeMap::new(),
            signer: None,
            acting: Acting::default(),
            doing: None,
            is_not_saved: false,
            group_with_an_untold_change: None,
            after_the_set_up: None,
            has_no_secure_enclave: false,
            ways: BTreeMap::new(),
            groups_not_admitted: BTreeSet::new(),
            held: BTreeMap::new(),
            last_number: 0,
            adding: None,
            code_holds_until: String::new(),
            next_code_at: kept_pairings
                .next_code_at(seconds)
                .map_or_default(time_of_day),
            kept_pairings,
            removed_everywhere: Vec::new(),
            entering: None,
            network,
            sleeps: Sleeps::seen_at(awake_at(now), Duration::from_millis(milliseconds)),
            page: None,
            scrolled: 0.0,
            news: Vec::new(),
        }
    }

    fn milliseconds(&self) -> u64 {
        (self.clocks.milliseconds)()
    }

    fn seconds(&self) -> u64 {
        (self.clocks.seconds_since_1970)()
    }

    fn tell(&mut self, text: impl Into<String>) {
        self.news.push(News::Happened(text.into()));
    }

    #[must_use]
    pub fn name_of(&self, device: DeviceId) -> String {
        [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.trust.record(kind))
            .chain(self.records.values())
            .find_map(|record| record.names().remove(&device))
            .map_or_default(|name| spoken_name(&name))
    }

    fn digits_of(&self, device: DeviceId) -> String {
        [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.trust.record(kind))
            .find_map(|record| record.card_of(device))
            .map_or_default(|card| card.keys().digits())
    }

    pub fn advance(&mut self, now: Instant) -> Vec<News> {
        self.now = now;
        let look = Sleeps::seen_at(awake_at(now), Duration::from_millis(self.milliseconds()));
        let the_computer_woke = self.sleeps.are_followed_by(look);
        for heard in self.line.advance(now) {
            self.hear(heard);
        }
        self.advance_the_act();
        self.look_for_a_change_of_the_computer(the_computer_woke);
        self.advance_the_connections();
        self.advance_the_pairings();
        self.send_the_frames();
        std::mem::take(&mut self.news)
    }

    fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Reached => self.the_holder_is_reached(),
            Heard::Lost => {
                self.trust = KnownTrust::default();
                self.after_the_set_up = None;
                if let Some(result) = self.acting.the_holder_is_lost() {
                    self.act_is_over(result);
                }
            }
            Heard::Told(ToApp::NumberForAnAct(number)) => {
                let seconds = self.seconds();
                let result = match &self.signer {
                    Some(signer) => self.acting.take_the_number(number, (signer, seconds)),
                    None => None,
                };
                if let Some(result) = result {
                    self.act_is_over(result);
                }
            }
            Heard::Told(ToApp::AnswerToAnAct(answer)) => {
                if let Some(result) = self.acting.take_the_answer(answer) {
                    self.act_is_over(result);
                }
            }
            Heard::Told(ToApp::AnswerToSettingUp(answer)) => self.hear_of_the_set_up(answer),
            Heard::Told(told) => self.hear_of_the_trust(told),
        }
    }

    fn hear_of_the_set_up(&mut self, answer: AnswerToSettingUp) {
        match answer {
            AnswerToSettingUp::Done => self.go_on_after_the_set_up(),
            AnswerToSettingUp::WouldLeaveItsGroups => {
                self.after_the_set_up = None;
                self.show(Page::SettingUp);
            }
            AnswerToSettingUp::NoSecureEnclave => {
                self.after_the_set_up = None;
                self.has_no_secure_enclave = true;
            }
            AnswerToSettingUp::NotMade => {
                self.after_the_set_up = None;
                self.tell("이 컴퓨터의 연결 설정을 만들지 못했어요. 다시 시도해 주세요");
            }
        }
    }

    fn hear_of_the_trust(&mut self, told: ToApp) {
        let tells_the_keys = matches!(told, ToApp::OwnKeys(_));
        let tells_a_record = matches!(&told, ToApp::RecordOfAGroup(part) if !part.more_follows);
        let is_saved = matches!(told, ToApp::TrustOnDisk(TrustOnDisk::Saved));
        let open_before = self.trust.removals.clone().unwrap_or_default();
        let attached_before = self.trust.attached.clone().unwrap_or_default();
        self.trust.take(told);
        for device in self.trust.attached.iter().flatten() {
            if !attached_before.contains(device) {
                self.kept_pairings.note_that_it_joined_or_left(*device);
            }
        }
        self.tell_what_is_removed_everywhere(&open_before);
        if is_saved {
            self.is_not_saved = false;
        }
        if tells_the_keys {
            self.read_the_keys();
            self.go_on_after_the_set_up();
        }
        if tells_a_record {
            self.records_changed();
        }
    }

    fn tell_what_is_removed_everywhere(&mut self, open_before: &[OpenRemoval]) {
        let is_open = |removal: &OpenRemoval| {
            self.trust
                .removals
                .iter()
                .flatten()
                .any(|open| open.statement == removal.statement)
        };
        let still_holds = |device: DeviceId| {
            [GroupKind::Personal, GroupKind::Organization]
                .into_iter()
                .filter(|kind| !self.trust.was_removed_from(*kind))
                .filter_map(|kind| self.trust.record(kind))
                .any(|record| record.removal_of(device).is_some())
        };
        let names: Vec<String> = open_before
            .iter()
            .filter(|removal| !is_open(removal))
            .map(|removal| device_of(removal.removed))
            .filter(|device| still_holds(*device))
            .map(|device| self.name_of(device))
            .collect();
        for name in names {
            self.tell(format!(
                "{} 모든 컴퓨터에서 제거됐어요",
                as_the_topic(&name)
            ));
            self.removed_everywhere.push(name);
        }
    }

    fn read_the_keys(&mut self) {
        self.signer = match self.trust.own_keys {
            Some(OwnKeys::Made(_)) => match Signer::in_the_folder((&self.folder, &self.enclave)) {
                Ok(signer) => Some(signer),
                Err(NoSigner::NoKeys) => None,
                Err(cause @ NoSigner::NotRead(_)) => {
                    eprintln!("hanji-app: {cause}");
                    None
                }
            },
            Some(OwnKeys::NotMade | OwnKeys::OfAnotherComputer) | None => None,
        };
    }

    fn records_changed(&mut self) {
        for kind in [GroupKind::Personal, GroupKind::Organization] {
            let Some(record) = self.trust.record(kind).cloned() else {
                continue;
            };
            let group = record.group();
            let known: BTreeSet<_> = self
                .records
                .get(&group)
                .map_or_default(Record::to_give)
                .iter()
                .map(Statement::identity)
                .collect();
            let new: Vec<Statement> = record
                .to_give()
                .into_iter()
                .filter(|statement| !known.contains(&statement.identity()))
                .collect();
            self.give_to_the_channels(group, &new);
            self.records.insert(group, record);
        }
        self.end_what_lost_its_place();
    }

    fn look_for_a_change_of_the_computer(&mut self, the_computer_woke: bool) {
        if the_computer_woke {
            self.line
                .send(&FromApp::ChangeOfTheComputer(ChangeOfTheComputer::ItWoke));
            self.the_computer_woke();
        }
        let network_changed = self.network.as_mut().is_some_and(|network| {
            network.has_changed().unwrap_or_else(|cause| {
                eprintln!("hanji-app: a change of the network was not read: {cause}");
                false
            })
        });
        if network_changed {
            self.line.send(&FromApp::ChangeOfTheComputer(
                ChangeOfTheComputer::TheNetworkChanged,
            ));
            self.the_network_changed();
        }
    }

    fn advance_the_act(&mut self) {
        let Some(step) = self.acting.advance(self.now) else {
            return;
        };
        match step {
            Ok(message) => {
                if !self.may_still_be_done() {
                    self.acting = Acting::default();
                    self.doing = None;
                } else if !self.line.send(&message) {
                    self.acting = Acting::default();
                    self.act_is_over(Err(NotDone::NotAnswered));
                }
            }
            Err(cause) => self.act_is_over(Err(cause)),
        }
    }

    fn act_is_over(&mut self, result: Result<Done, NotDone>) {
        let doing = self.doing.take();
        match result {
            Ok(done) => {
                if done == Done::AndNotSaved {
                    self.is_not_saved = true;
                }
                self.act_was_done(doing);
            }
            Err(NotDone::NotConfirmed) => {}
            Err(NotDone::Refused(refusal)) => self.tell(texts::why_an_act_was_refused(refusal)),
            Err(NotDone::NotAnswered) => self.tell(texts::NOT_ANSWERED),
            Err(cause @ NotDone::NotSigned(enclave::Failure::NotRestored(_))) => {
                eprintln!("hanji-app: {cause}");
                self.tell(texts::KEYS_ARE_GONE);
            }
            Err(
                cause @ (NotDone::NotSigned(_) | NotDone::NotStarted(_) | NotDone::NotWritten(_)),
            ) => {
                eprintln!("hanji-app: {cause}");
                self.tell(texts::NOT_SIGNED);
            }
        }
    }

    #[must_use]
    pub fn lasting(&self) -> Vec<(LastingState, Option<String>)> {
        let attached = self
            .trust
            .attached
            .as_ref()
            .filter(|attached| !attached.is_empty())
            .map(|attached| {
                let names: Vec<String> = attached
                    .iter()
                    .map(|device| self.name_of(*device))
                    .collect();
                format!("{}에서 보고 있어요", names.join(", "))
            });
        let is_not_at_the_relay = self
            .trust
            .removals
            .as_ref()
            .is_some_and(|removals| removals.iter().any(|removal| !removal.is_at_the_relay));
        let when = |is_so: bool, text: &str| is_so.then(|| text.to_owned());
        let asked = self
            .question_to_the_person()
            .filter(|_| texts::THE_SYSTEM_DOES_NOT_SAY_WHAT_IT_ASKS_FOR)
            .map(|question| format!("{}. {question}", texts::ANSWER_THE_SYSTEM));
        vec![
            (LastingState::PersonIsAsked, asked),
            (LastingState::DeviceAttached, attached),
            (
                LastingState::RemovalNotAtTheRelay,
                when(is_not_at_the_relay, texts::REMOVAL_IS_NOT_AT_THE_RELAY),
            ),
            (
                LastingState::ChangeNotTold,
                when(self.has_an_untold_change(), texts::CHANGE_IS_NOT_TOLD),
            ),
            (
                LastingState::TrustNotSaved,
                when(self.is_not_saved, texts::NOT_SAVED),
            ),
            (
                LastingState::AccessNotLogged,
                when(
                    self.trust.log_of_access == Some(LogOfAccess::LinesAreDropped),
                    texts::LOG_IS_NOT_WRITTEN,
                ),
            ),
            (
                LastingState::NewerVersionNeeded,
                when(self.needs_a_newer_version(), texts::NEWER_VERSION_IS_NEEDED),
            ),
            (LastingState::RemovedFromAGroup, self.why_it_was_removed()),
        ]
    }

    fn needs_a_newer_version(&self) -> bool {
        [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.trust.record(kind))
            .any(|record| record.newer_version() != NewerVersion::NotNeeded)
    }

    fn why_it_was_removed(&self) -> Option<String> {
        if self.trust.was_removed_from(GroupKind::Personal) {
            return Some(texts::REMOVED_FROM_THE_PERSONAL_GROUP.to_owned());
        }
        let organization = self
            .trust
            .record(GroupKind::Organization)
            .filter(|_| self.trust.was_removed_from(GroupKind::Organization))?;
        Some(format!(
            "이 컴퓨터는 {}에서 제거됐어요. 다시 연결하려면 연결 설정을 새로 해 주세요",
            spoken_name(&organization.founding().name)
        ))
    }

    pub fn interests(&self) -> Interests {
        let mut interests = self.line.interests();
        interests.extend(self.acting.interests());
        for way in self.ways.values() {
            interests.extend(way.interests());
        }
        for call in self.held.values().flat_map(Held::calls) {
            interests.extend(call.interests());
        }
        if let Some(adding) = &self.adding {
            interests.extend(adding.interests());
        }
        if let Some(entering) = &self.entering {
            interests.extend(entering.interests());
        }
        if let Some(network) = &self.network {
            interests.wait_to_read(network);
        }
        interests
    }

    #[must_use]
    pub fn question_to_the_person(&self) -> Option<&str> {
        self.after_the_set_up
            .as_ref()
            .map(|_| texts::MAKES_ITS_KEYS)
            .or_else(|| self.acting.question_to_the_person())
            .or_else(|| self.entering.as_ref()?.question_to_the_person())
    }

    #[must_use]
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        let milliseconds = self.milliseconds();
        let woken_at = self
            .wakes_of_the_connections()
            .into_iter()
            .chain(self.adding.as_ref().and_then(Adding::wakes_at))
            .chain(self.entering.as_ref().and_then(Entering::wakes_at))
            .min()
            .map(|at| now + Duration::from_millis(at.saturating_sub(milliseconds)));
        let looks_at = self
            .looks_for_a_sleep()
            .then(|| now + LONGEST_TIME_BETWEEN_TWO_LOOKS);
        let has_news = !self.news.is_empty();
        [
            has_news.then_some(now),
            self.line.next_change(),
            self.acting.next_change(),
            woken_at,
            looks_at,
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn looks_for_a_sleep(&self) -> bool {
        !self.ways.is_empty() || self.adding.is_some() || self.entering.is_some()
    }
}
