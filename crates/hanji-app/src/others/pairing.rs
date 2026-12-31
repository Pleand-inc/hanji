use hanji_channel::{Code, PairingEnd};
use hanji_holder::carrier::Room;
use hanji_protocol::trust::{DeviceIdentity, FromApp, OwnKeys, Pairing, PairingResult, SetUp};
use hanji_trust::{
    Body, Card, DeviceId, Founding, GroupId, GroupKind, Narrowing, Record, Widening,
};

use crate::others::acting::{ActToDo, Signing};
use crate::others::adding::{Adding, AddingEnd, FromAdding};
use crate::others::asked_by::AskedBy;
use crate::others::joining::{Entering, FromJoining, JoiningEnd};
use crate::others::pages::{Page, name_of_the_group};
use crate::others::texts::{self, as_the_object, spoken_name};
use crate::others::texts_for_commands::{self, asked_by_a_command};
use crate::others::time_of_day::time_of_day;
use crate::others::way::Way;
use crate::others::{AfterTheSetUp, Doing, Others};

const NO_GROUP_YET: GroupId = GroupId::from_bytes([0; 32]);
const MILLISECONDS_IN_A_SECOND: u64 = 1_000;

const fn result_of(end: PairingEnd) -> PairingResult {
    match end {
        PairingEnd::CodeDidNotMatch => PairingResult::CodeDidNotMatch,
        PairingEnd::CodeExpired => PairingResult::CodeExpired,
        PairingEnd::KeysNotProven => PairingResult::KeysNotProven,
        PairingEnd::NameNotAllowed => PairingResult::NameNotAllowed,
        PairingEnd::NotApproved => PairingResult::NotApproved,
        PairingEnd::RecordNotValid => PairingResult::RecordNotValid,
        PairingEnd::PairingBroken => PairingResult::PairingBroken,
        PairingEnd::OtherEndLeft => PairingResult::OtherEndLeft,
        PairingEnd::Cancelled => PairingResult::Cancelled,
    }
}

const fn result_of_adding(end: AddingEnd) -> PairingResult {
    match end {
        AddingEnd::Joined => PairingResult::Joined,
        AddingEnd::Pairing(end) => result_of(end),
        AddingEnd::RelayDidNotAnswer
        | AddingEnd::NoRoomIsFree
        | AddingEnd::CodeWasNotDrawn
        | AddingEnd::RelayWasLost => PairingResult::PairingBroken,
    }
}

const fn result_of_joining(end: JoiningEnd) -> PairingResult {
    match end {
        JoiningEnd::Joined => PairingResult::Joined,
        JoiningEnd::Pairing(end) => result_of(end),
        JoiningEnd::KeysWereNotShown => PairingResult::Cancelled,
        JoiningEnd::NotReached(_) => PairingResult::PairingBroken,
    }
}

fn told_of(device: Option<DeviceId>) -> Option<DeviceIdentity> {
    device.map(|device| DeviceIdentity(*device.bytes()))
}

impl Others {
    pub(super) fn question(&self, act: &str, device: DeviceId) -> String {
        format!(
            "{act}: {} ({})",
            self.name_of(device),
            self.digits_of(device)
        )
    }

    pub(super) fn begin_an_act(&mut self, doing: Doing, act: ActToDo) {
        if self.acting.is_at_work() {
            self.complain(texts::ANOTHER_ACT_IS_AT_WORK);
            return;
        }
        let act = match act {
            ActToDo::Sign { .. } if self.signer.is_none() => {
                self.complain(texts::NOT_SIGNED);
                return;
            }
            ActToDo::Sign { what, question } if self.asked_by == AskedBy::ACommand => {
                ActToDo::Sign {
                    what,
                    question: asked_by_a_command(&question),
                }
            }
            ActToDo::Sign { .. } | ActToDo::Narrow(_) => act,
        };
        let message = self.acting.begin(act, self.now);
        if self.line.send(&message) {
            self.doing = Some(doing);
            self.acts_for = self.asked_by;
        } else {
            self.acting = super::Acting::default();
            self.complain(texts::NOT_ANSWERED);
        }
    }

    pub(super) fn state(
        &mut self,
        doing: Doing,
        (kind, body, question): (GroupKind, Body, String),
    ) {
        let Some(group) = self.trust.record(kind).map(Record::group) else {
            return;
        };
        let what = Signing::State(group, Box::new(body));
        self.begin_an_act(doing, ActToDo::Sign { what, question });
    }

    pub(super) fn widen(&mut self, doing: Doing, (widening, question): (Widening, String)) {
        let what = Signing::Widen(widening);
        self.begin_an_act(doing, ActToDo::Sign { what, question });
    }

    pub(super) fn narrow(&mut self, narrowing: Narrowing) {
        self.begin_an_act(Doing::Changes, ActToDo::Narrow(narrowing));
    }

    pub(super) fn may_still_be_done(&self) -> bool {
        match &self.doing {
            Some(Doing::Approves(device, _)) => self
                .adding
                .as_ref()
                .and_then(|adding| adding.approval(self.milliseconds()))
                .is_some_and(|approval| approval.card.identity() == *device),
            Some(Doing::Joins { .. }) => self
                .entering
                .as_ref()
                .is_some_and(|entering| entering.invitation().is_some()),
            Some(
                Doing::Founds | Doing::Removes(..) | Doing::ChangesTheOrganization | Doing::Changes,
            )
            | None => true,
        }
    }

    pub(super) fn act_was_done(&mut self, doing: Option<Doing>) {
        match doing {
            Some(Doing::Founds) => self.show(Page::List),
            Some(Doing::Approves(device, name)) => {
                self.kept_pairings.note_the_approval_of(device);
                let is_of_the_device = |adding: &&mut Adding| {
                    adding
                        .introduced()
                        .is_some_and(|introduced| introduced.card.identity() == device)
                };
                if let Some(adding) = self.adding.as_mut().filter(is_of_the_device) {
                    adding.was_approved();
                }
                self.tell(format!("{} 추가했어요", as_the_object(&name)));
                self.give_the_record();
            }
            Some(Doing::Joins {
                opens,
                turns_off,
                kind,
                group,
                approving,
            }) => {
                let told = self.entering.as_mut().map_or_default(Entering::was_joined);
                self.take_from_joining(told);
                self.entering = None;
                self.show(Page::List);
                self.tell(format!("{group}에 참여했어요. {approving}에서 추가했어요"));
                if turns_off {
                    self.tell(texts::TURNED_OFF_BY_JOINING);
                } else if opens {
                    self.say(texts_for_commands::TURNED_ON);
                } else if kind == GroupKind::Organization {
                    self.say(texts_for_commands::LEFT_AS_IT_WAS);
                }
            }
            Some(Doing::Removes(kind, device)) => {
                self.kept_pairings.note_that_it_joined_or_left(device);
                let stays = kind == GroupKind::Personal
                    && self
                        .trust
                        .record(GroupKind::Organization)
                        .is_some_and(|record| record.admits(device, self.seconds()));
                self.show(if stays {
                    Page::StillInTheOrganization(device)
                } else {
                    Page::List
                });
            }
            Some(Doing::ChangesTheOrganization) => self.the_organization_was_changed(),
            Some(Doing::Changes) | None => {
                if matches!(self.page, Some(Page::LettingIn(_))) {
                    self.show(Page::List);
                }
            }
        }
    }

    pub(super) fn go_on_after_the_set_up(&mut self) {
        let has_new_keys = matches!(self.trust.own_keys, Some(OwnKeys::Made(_)));
        if !has_new_keys || self.signer.is_none() {
            return;
        }
        let after = self.after_the_set_up.take();
        self.on_behalf_of(self.sets_up_for, |others| match after {
            Some(AfterTheSetUp::Founds(kind, name)) => others.found(kind, name),
            Some(AfterTheSetUp::Enters(code)) => others.enter(code),
            Some(AfterTheSetUp::Nothing) => others.show(Page::List),
            None => {}
        });
    }

    pub(super) fn asks_to_be_set_up_anew(&mut self) {
        match self.asked_by {
            AskedBy::TheWindow => self.show(Page::SettingUp),
            AskedBy::ACommand => self.fail_the_command(texts_for_commands::KEYS_TO_BE_RESET),
        }
    }

    fn sets_up_first(&mut self, after: AfterTheSetUp) {
        if self.holder_is_too_old_for_keys() {
            self.complain(texts::HOLDER_IS_OLDER);
            return;
        }
        match self.trust.own_keys {
            Some(OwnKeys::OfAnotherComputer) => self.asks_to_be_set_up_anew(),
            Some(OwnKeys::NotMade) => {
                self.has_no_secure_enclave = false;
                self.set_up(after, false);
            }
            Some(OwnKeys::Made(_)) => self.complain(texts::NOT_SIGNED),
            None => self.complain(texts::NOT_ANSWERED),
        }
    }

    pub(super) fn set_up(&mut self, after: AfterTheSetUp, gives_up_its_groups: bool) {
        if self.after_the_set_up.is_some() && self.sets_up_for != self.asked_by {
            self.complain(texts::ANOTHER_ACT_IS_AT_WORK);
            return;
        }
        self.after_the_set_up = Some(after);
        self.sets_up_for = self.asked_by;
        let asked = FromApp::SetUp(SetUp {
            gives_up_its_groups,
        });
        if !self.line.send(&asked) {
            self.after_the_set_up = None;
            self.complain(texts::NOT_ANSWERED);
        }
    }

    pub(super) fn found(&mut self, kind: GroupKind, name: String) {
        let Some(keys) = self.signer.as_ref().map(|signer| signer.keys.public) else {
            self.sets_up_first(AfterTheSetUp::Founds(kind, name));
            return;
        };
        let digits = keys.digits();
        let founder = match Card::new(keys, self.name_of_this_computer.clone()) {
            Ok(founder) => founder,
            Err(cause) => {
                eprintln!("hanji-app: this computer has no name for a group: {cause}");
                self.complain(texts::NOT_SIGNED);
                return;
            }
        };
        let own = spoken_name(&self.name_of_this_computer);
        let question = match kind {
            GroupKind::Personal => format!("내 기기 만들기: {own} ({digits})"),
            GroupKind::Organization => {
                format!("조직 만들기: {}, {own} ({digits})", spoken_name(&name))
            }
        };
        let body = Body::Found(Founding {
            kind,
            name,
            founder,
        });
        let what = Signing::State(NO_GROUP_YET, Box::new(body));
        self.begin_an_act(Doing::Founds, ActToDo::Sign { what, question });
    }

    pub(super) fn add_to(&mut self, kind: GroupKind) {
        self.the_window_starts_a_pairing();
        if let Some(mut adding) = self.adding.take() {
            let told = adding.refuse();
            self.take_from_adding(told);
        }
        self.show(Page::Adding);
        if self.kept_pairings.next_code_at(self.seconds()).is_some() {
            return;
        }
        let Some(group) = self.trust.record(kind).map(Record::group) else {
            return;
        };
        self.adding = Some(Adding::to((kind, self.asked_by), self.milliseconds()));
        self.has_to_reach(group);
    }

    pub(super) fn group_of_the_adding(&self) -> Option<GroupId> {
        let adding = self.adding.as_ref().filter(|adding| !adding.is_over())?;
        self.trust.record(adding.kind).map(Record::group)
    }

    pub(super) fn a_room_was_opened(&mut self, room: Room) {
        let now = self.milliseconds();
        let told = match (&mut self.adding, &self.way) {
            (Some(adding), Some(way)) => adding.the_room_is_open(room, (way, now)),
            (Some(_) | None, _) => Vec::new(),
        };
        self.take_from_adding(told);
    }

    pub(super) fn no_room_is_free(&mut self) {
        let told = self.adding.as_mut().map_or_default(Adding::no_room_is_free);
        self.take_from_adding(told);
    }

    pub(super) fn the_way_of_a_pairing_is_cut(&mut self, group: GroupId) {
        if self.group_of_the_adding() != Some(group) {
            return;
        }
        let told = self.adding.as_mut().map_or_default(Adding::the_way_is_cut);
        self.take_from_adding(told);
    }

    pub(super) fn take_from_adding(&mut self, told: Vec<FromAdding>) {
        for one in told {
            match one {
                FromAdding::Started => {
                    self.line.send(&FromApp::Pairing(Pairing::Started));
                    self.code_holds_until = self
                        .adding
                        .as_ref()
                        .and_then(Adding::holds_until)
                        .map_or_default(|until| self.time_of_day_at(until));
                }
                FromAdding::ComparesWithTheRecord => {
                    let seconds = self.seconds();
                    let told = match &mut self.adding {
                        Some(adding) => self
                            .trust
                            .record(adding.kind)
                            .map_or_default(|record| adding.compare_with(record, seconds)),
                        None => Vec::new(),
                    };
                    self.take_from_adding(told);
                }
                FromAdding::Ended {
                    was_started,
                    device,
                    end,
                    outcome,
                } => {
                    let now = self.seconds();
                    self.kept_pairings.note_the_end_of_a_code(outcome, now);
                    self.next_code_at = self
                        .kept_pairings
                        .next_code_at(now)
                        .map_or_default(time_of_day);
                    if end == AddingEnd::Joined
                        && let Some(device) = device
                    {
                        self.kept_pairings.note_that_it_joined_or_left(device);
                    }
                    if was_started {
                        self.line.send(&FromApp::Pairing(Pairing::Ended {
                            device: told_of(device),
                            result: result_of_adding(end),
                        }));
                    }
                }
            }
        }
    }

    fn seconds_at(&self, milliseconds: u64) -> u64 {
        let later = milliseconds.saturating_sub(self.milliseconds()) / MILLISECONDS_IN_A_SECOND;
        self.seconds().saturating_add(later)
    }

    fn time_of_day_at(&self, milliseconds: u64) -> String {
        time_of_day(self.seconds_at(milliseconds))
    }

    fn keep_how_the_code_stands(&mut self) {
        let stands = self
            .adding
            .as_ref()
            .and_then(|adding| Some((adding.outcome(), adding.holds_until()?)));
        if let Some((outcome, holds_until)) = stands {
            let ends_at = self.seconds_at(holds_until);
            self.kept_pairings.note_how_a_code_stands(outcome, ends_at);
        }
    }

    pub(super) fn give_the_record(&mut self) {
        let Some(own) = self.trust.own_device() else {
            return;
        };
        let told = match &mut self.adding {
            Some(adding) => self
                .trust
                .record(adding.kind)
                .map_or_default(|record| adding.give_the_record((record, own))),
            None => Vec::new(),
        };
        self.take_from_adding(told);
    }

    pub(super) fn enter(&mut self, code: Code) {
        self.the_window_starts_a_pairing();
        let Some(keys) = self.signer.as_ref().map(|signer| signer.keys.public) else {
            self.sets_up_first(AfterTheSetUp::Enters(code));
            return;
        };
        let card = Card::new(keys, self.name_of_this_computer.clone());
        match (card, &self.way) {
            (Ok(card), Some(way)) => {
                let now = self.milliseconds();
                self.entering = Some(Entering::with((code, card), (way, now), self.asked_by));
                self.show(Page::Joining);
            }
            (Ok(_), None) => self.complain(self.why_there_is_no_way().text("")),
            (Err(cause), _) => {
                eprintln!("hanji-app: this computer has no name for a group: {cause}");
                self.complain(texts::NOT_SIGNED);
            }
        }
    }

    pub(super) fn join(&mut self, opens: bool) {
        let invitation = self
            .entering
            .as_ref()
            .filter(|entering| entering.asked_by == self.asked_by)
            .and_then(Entering::invitation);
        let Some(invitation) = invitation else {
            return;
        };
        let group = name_of_the_group(&invitation.record);
        let (name, digits) = invitation.record.card_of(invitation.approving).map_or_else(
            || (String::new(), String::new()),
            |card| (spoken_name(card.name()), card.keys().digits()),
        );
        let kind = invitation.record.kind();
        let is_personal = kind == GroupKind::Personal;
        let record = invitation.record.to_bytes();
        let doing = Doing::Joins {
            opens,
            turns_off: is_personal && !opens && self.trust.is_open == Some(true),
            kind,
            group: group.clone(),
            approving: name.clone(),
        };
        let (widening, act) = if opens {
            (
                Widening::JoinAndTurnOn(record),
                "참여, 다른 기기에서 열기 켜기",
            )
        } else {
            (Widening::Join(record), "참여")
        };
        self.widen(
            doing,
            (widening, format!("{group} {act}: {name} ({digits})")),
        );
    }

    pub(super) fn take_from_joining(&mut self, told: Vec<FromJoining>) {
        for one in told {
            let pairing = match one {
                FromJoining::Started => Some(Pairing::Started),
                FromJoining::Ended {
                    was_started,
                    device,
                    end,
                } => was_started.then(|| Pairing::Ended {
                    device: told_of(device),
                    result: result_of_joining(end),
                }),
            };
            if let Some(pairing) = pairing {
                self.line.send(&FromApp::Pairing(pairing));
            }
        }
    }

    pub(super) fn advance_the_pairings(&mut self) {
        let now = self.milliseconds();
        let told = self
            .adding
            .as_mut()
            .map_or_default(|adding| adding.advance(now));
        self.take_from_adding(told);
        self.keep_how_the_code_stands();
        self.give_the_record();
        if let Some(group) = self.group_of_the_adding()
            && let (Some(way), Some(adding)) = (self.ways.get_mut(&group), &mut self.adding)
            && way.is_a_member()
            && adding.asks_for_its_room()
        {
            Way::ask_for_a_room(way);
        }
        let seconds = self.seconds();
        let told = match (&mut self.entering, &self.signer) {
            (Some(entering), Some(signer)) => entering.advance(signer, (now, seconds)),
            (Some(_) | None, _) => Vec::new(),
        };
        self.take_from_joining(told);
    }
}
