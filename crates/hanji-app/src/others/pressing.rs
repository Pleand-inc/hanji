use std::collections::BTreeSet;

use hanji_channel::Code;
use hanji_configuration::pipe::told::Key;
use hanji_protocol::numbers::TabNumber;
use hanji_trust::{Body, DeviceId, GroupKind, Narrowing, Record, Removal, Widening};

use crate::name_field::{FieldStep, NameField};
use crate::others::adding::ShownAdding;
use crate::others::asked_by::AskedBy;
use crate::others::pages::{EntryToMark, Page, RemovalInMind};
use crate::others::press::{FromThePanel, Press};
use crate::others::refused_groups::as_the_operator_lists_it;
use crate::others::texts::{LET_IT_OPEN, spoken_name};
use crate::others::time_of_day::day_and_time;
use crate::others::{AfterTheSetUp, Doing, Others};

const NO_TAB: TabNumber = TabNumber(0);

impl Others {
    pub fn open_the_list(&mut self) {
        self.page = Some(Page::List);
        self.scrolled = 0.0;
        self.commands.rest_until = None;
    }

    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.page.is_some()
    }

    #[must_use]
    pub const fn scrolled(&self) -> f32 {
        self.scrolled
    }

    pub fn scroll(&mut self, (down, furthest): (f32, f32)) {
        self.scrolled = (self.scrolled + down).clamp(0.0, furthest);
    }

    pub fn close(&mut self) {
        self.stop_the_pairings_of(AskedBy::TheWindow);
        self.page = None;
    }

    pub(super) fn stop_the_pairings_of(&mut self, asked_by: AskedBy) {
        let to_stop = self.adding.take_if(|adding| {
            adding.asked_by == asked_by
                && !matches!(adding.shown(), ShownAdding::WaitsForTheJoining(_))
        });
        if let Some(mut adding) = to_stop {
            let told = adding.refuse();
            self.take_from_adding(told);
        }
        let to_stop = self
            .entering
            .take_if(|entering| entering.asked_by == asked_by);
        if let Some(mut entering) = to_stop {
            let told = entering.cancel();
            self.take_from_joining(told);
        }
    }

    const fn field(&mut self) -> Option<&mut NameField> {
        match &mut self.page {
            Some(Page::NamingAnOrganization(field) | Page::TypingACode { field, .. }) => {
                Some(field)
            }
            Some(
                Page::List
                | Page::SettingUp
                | Page::Adding
                | Page::Joining
                | Page::Device(..)
                | Page::LettingIn(_)
                | Page::Removing(_)
                | Page::StillInTheOrganization(_),
            )
            | None => None,
        }
    }

    #[must_use]
    pub const fn has_a_field(&self) -> bool {
        matches!(
            self.page,
            Some(Page::NamingAnOrganization(_) | Page::TypingACode { .. })
        )
    }

    pub fn insert(&mut self, text: &str) {
        if let Some(field) = self.field() {
            field.insert(text);
        }
    }

    pub fn compose(&mut self, text: &str) {
        if let Some(field) = self.field() {
            field.compose(text);
        }
    }

    pub fn press_a_key(&mut self, key: &Key) -> Option<FromThePanel> {
        let is_of_a_code = matches!(self.page, Some(Page::TypingACode { .. }));
        let step = self.field().map(|field| field.press(key));
        match step {
            Some(FieldStep::Saves(_)) => self.press(if is_of_a_code {
                Press::EnterTheCode
            } else {
                Press::FoundTheOrganization
            }),
            Some(FieldStep::Closes) => self.press(Press::GoBack),
            None if key.code == crate::keys::table::CODE_OF_ESCAPE => self.press(Press::GoBack),
            Some(FieldStep::StaysOpen) | None => None,
        }
    }

    pub fn press(&mut self, press: Press) -> Option<FromThePanel> {
        if press.needs_a_relay()
            && let Some(why) = self.why_no_relay_is_used()
        {
            self.tell(why.text(""));
            return None;
        }
        match press {
            Press::Choose(chosen) => {
                self.close();
                return Some(FromThePanel::Chose(chosen));
            }
            Press::ConnectAgain => {
                self.try_at_once();
                return Some(FromThePanel::ConnectAgain);
            }
            Press::CopyTheGroup(group) => {
                return Some(FromThePanel::Copied(as_the_operator_lists_it(group)));
            }
            Press::Close => self.close(),
            Press::GoBack | Press::DoNotAdd | Press::DoNotJoin => self.go_back(),
            Press::TurnOn
            | Press::TurnOff
            | Press::LetIn(_)
            | Press::TakeOff(_)
            | Press::EndTheChannelOf(_)
            | Press::MakeAnAdministrator(_)
            | Press::Renew => self.press_for_an_act(press),
            Press::FoundThePersonalGroup => {
                self.found(GroupKind::Personal, String::new());
            }
            Press::NameAnOrganization => {
                self.show(Page::NamingAnOrganization(NameField::of(NO_TAB, "")));
            }
            Press::FoundTheOrganization => {
                if let Some(name) = self.field().map(|field| field.text().to_owned()) {
                    self.found(GroupKind::Organization, name);
                }
            }
            Press::Add(kind) => self.add_to(kind),
            Press::MarkAsAnAdministrator(is_marked) => {
                if let Some(adding) = &mut self.adding {
                    adding.approves_an_administrator = is_marked;
                }
            }
            Press::Approve => self.approve(),
            Press::TypeACode => self.show(Page::TypingACode {
                field: NameField::of(NO_TAB, ""),
                is_wrong: false,
            }),
            Press::EnterTheCode => self.enter_what_was_typed(),
            Press::Join => self.join(false),
            Press::StartTheSetUp => self.show(Page::SettingUp),
            Press::SetUpAnew => self.set_up(AfterTheSetUp::Nothing, true),
            Press::AskWhetherToLetIn(device) => self.show(Page::LettingIn(device)),
            Press::Show(kind, device) => self.show(Page::Device(kind, device)),
            Press::StartTheRemoval(kind, device) => self.start_the_removal((kind, device)),
            Press::Keep(statement, is_kept) => {
                if let Some(Page::Removing(removal)) = &mut self.page {
                    if is_kept {
                        removal.kept.insert(statement);
                    } else {
                        removal.kept.remove(&statement);
                    }
                }
            }
            Press::Remove => self.remove(),
        }
        None
    }

    fn go_back(&mut self) {
        self.stop_the_pairings_of(AskedBy::TheWindow);
        if self.page == Some(Page::List) {
            self.page = None;
        } else {
            self.show(Page::List);
        }
    }

    fn change_the_organization(&mut self, body: Body, question: String) {
        let stated = (GroupKind::Organization, body, question);
        self.state(Doing::ChangesTheOrganization, stated);
    }

    pub(super) fn press_for_an_act(&mut self, press: Press) {
        match press {
            Press::TurnOn => {
                let digits = self.trust.own().map_or_default(|own| own.digits());
                let question = format!(
                    "다른 기기에서 열기 켜기: {} ({digits})",
                    spoken_name(&self.name_of_this_computer)
                );
                self.widen(Doing::Changes, (Widening::TurnOn, question));
            }
            Press::TurnOff => self.narrow(Narrowing::TurnOff),
            Press::TakeOff(device) => self.narrow(Narrowing::TakeOff(device)),
            Press::EndTheChannelOf(device) => self.narrow(Narrowing::EndChannel(device)),
            Press::LetIn(device) => {
                let question = self.question(LET_IT_OPEN, device);
                self.widen(Doing::Changes, (Widening::LetIn(device), question));
            }
            Press::MakeAnAdministrator(device) => {
                let question = self.question("관리자로 지정", device);
                self.change_the_organization(Body::MakeAdministrator(device), question);
            }
            Press::Renew => {
                let places = self.places_to_renew();
                let named: Vec<String> = places
                    .iter()
                    .map(|device| {
                        format!("{} ({})", self.name_of(*device), self.digits_of(*device))
                    })
                    .collect();
                let question = format!("연장: {}", named.join(", "));
                self.change_the_organization(Body::Renew(places), question);
            }
            Press::Close
            | Press::GoBack
            | Press::Choose(_)
            | Press::ConnectAgain
            | Press::FoundThePersonalGroup
            | Press::NameAnOrganization
            | Press::FoundTheOrganization
            | Press::Add(_)
            | Press::MarkAsAnAdministrator(_)
            | Press::Approve
            | Press::DoNotAdd
            | Press::TypeACode
            | Press::EnterTheCode
            | Press::Join
            | Press::DoNotJoin
            | Press::StartTheSetUp
            | Press::SetUpAnew
            | Press::Show(..)
            | Press::StartTheRemoval(..)
            | Press::Keep(..)
            | Press::AskWhetherToLetIn(_)
            | Press::Remove
            | Press::CopyTheGroup(_) => {}
        }
    }

    pub(super) fn approve(&mut self) {
        let now = self.milliseconds();
        let asked_by = self.asked_by;
        let adding = self.adding.as_ref();
        let Some(adding) = adding.filter(|adding| adding.asked_by == asked_by) else {
            return;
        };
        let (Some(approval), Some(introduction)) = (adding.approval(now), adding.introduced())
        else {
            return;
        };
        let kind = adding.kind;
        let name = spoken_name(&introduction.shown_name);
        let device = approval.card.identity();
        let doing = Doing::Approves(device, name.clone());
        let is_only_given_the_record = introduction.is_a_member_already && !approval.administrator;
        if is_only_given_the_record {
            self.act_was_done(Some(doing));
            return;
        }
        let act = if approval.administrator {
            "관리자로 기기 추가"
        } else {
            "기기 추가"
        };
        let question = format!("{act}: {name} ({})", introduction.digits);
        self.state(doing, (kind, Body::Approve(approval), question));
    }

    fn enter_what_was_typed(&mut self) {
        let Some(typed) = self.field().map(|field| field.text().to_owned()) else {
            return;
        };
        match Code::typed(&typed) {
            Ok(code) => self.enter(code),
            Err(cause) => {
                eprintln!("hanji-app: the typed code was not taken: {cause}");
                if let Some(Page::TypingACode { is_wrong, .. }) = &mut self.page {
                    *is_wrong = true;
                }
            }
        }
    }

    fn start_the_removal(&mut self, (kind, device): (GroupKind, DeviceId)) {
        let now = self.seconds();
        let entries = self
            .trust
            .record(kind)
            .map_or_default(|record| Record::entries_of_a_removal(record, device, now))
            .into_iter()
            .map(|entry| EntryToMark {
                signed: day_and_time(entry.signed_at),
                entry,
            })
            .collect();
        self.show(Page::Removing(RemovalInMind {
            kind,
            device,
            entries,
            kept: BTreeSet::new(),
        }));
    }

    fn remove(&mut self) {
        let Some(Page::Removing(removal)) = &self.page else {
            return;
        };
        let (kind, device) = (removal.kind, removal.device);
        let kept = removal.kept.iter().copied().collect();
        let question = self.question("제거", device);
        let body = Body::Remove(Removal { device, kept });
        self.state(Doing::Removes(kind, device), (kind, body, question));
    }
}
