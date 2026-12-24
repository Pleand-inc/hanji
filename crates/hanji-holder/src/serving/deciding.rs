use hanji_protocol::trust::{ActRefusal, AnswerToAnAct, ToApp};
use hanji_trust::{Act, Body, Moment, Narrowing, Refusal, Trust};

use super::acts_on_trust::{Kept, WaitsFor};
use super::apps::AppNumber;
use super::engine::Engine;
use super::holder::Holder;
use super::trust_in_force::Source;
use crate::log::Event;
use crate::records::{ChangeNumber, Fate};

#[derive(Debug)]
pub struct Offered {
    act: Act,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Direction {
    GivesTrust,
    TakesTrustAway,
}

const fn direction_of(act: &Act) -> Direction {
    match act {
        Act::Widen(_) => Direction::GivesTrust,
        Act::Narrow(_) => Direction::TakesTrustAway,
        Act::State(statement) => match statement.body() {
            Body::Remove(_) => Direction::TakesTrustAway,
            Body::Found(_)
            | Body::Approve(_)
            | Body::MakeAdministrator(_)
            | Body::Renew(_)
            | Body::Unknown(_) => Direction::GivesTrust,
        },
    }
}

const fn told(refusal: Refusal) -> ActRefusal {
    match refusal {
        Refusal::NotSigned => ActRefusal::NotSigned,
        Refusal::NumberNotValid => ActRefusal::NumberNotValid,
        Refusal::NotAllowedToSign => ActRefusal::NotAllowedToSign,
        Refusal::NotAMember => ActRefusal::NotAMember,
        Refusal::RecordNotValid => ActRefusal::RecordNotValid,
        Refusal::AlreadyInAGroup => ActRefusal::AlreadyInAGroup,
        Refusal::DeviceWasRemoved => ActRefusal::DeviceWasRemoved,
        Refusal::NameNotAllowed => ActRefusal::NameNotAllowed,
        Refusal::GroupIsFull => ActRefusal::GroupIsFull,
        Refusal::RecordIsFull => ActRefusal::RecordIsFull,
        Refusal::NotSaved => ActRefusal::NotSaved,
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn take_an_act(&mut self, from: AppNumber, bytes: &[u8]) -> Kept {
        let Ok(act) = Act::read(bytes) else {
            return Kept::Closed;
        };
        let moment = Moment {
            now: self.acts.seconds(),
            number_is_valid: self.number_is_valid(from, &act),
        };
        let Some(trust) = &self.acts.trust else {
            self.answer_without_a_place(from, &act);
            return Kept::Open;
        };
        match trust.after(&act, moment) {
            Err(Refusal::NotSigned) => self.refuse_an_act(from, Refusal::NotSigned),
            Err(refusal) => {
                self.use_the_number_up(from, &act);
                self.refuse_an_act(from, refusal);
            }
            Ok(next) => {
                self.use_the_number_up(from, &act);
                self.carry_out(from, (act, next));
            }
        }
        Kept::Open
    }

    fn answer_without_a_place(&mut self, from: AppNumber, act: &Act) {
        match act {
            Act::Narrow(_) => self.answer_an_act(from, AnswerToAnAct::Accepted),
            Act::Widen(_) | Act::State(_) => self.refuse_an_act(from, Refusal::NotSigned),
        }
    }

    fn number_is_valid(&self, from: AppNumber, act: &Act) -> bool {
        let moment = (self.now, self.acts.milliseconds());
        act.number().is_some_and(|number| {
            self.acts
                .apps
                .get(&from)
                .and_then(|app| app.given)
                .is_some_and(|given| given.holds_for(number, moment))
        })
    }

    fn use_the_number_up(&mut self, from: AppNumber, act: &Act) {
        if let Some(app) = self.acts.apps.get_mut(&from) {
            app.given
                .take_if(|given| act.number() == Some(given.number()));
        }
    }

    pub(super) fn answer_an_act(&mut self, to: AppNumber, answer: AnswerToAnAct) {
        self.answer_the_app(to, &ToApp::AnswerToAnAct(answer));
    }

    fn refuse_an_act(&mut self, from: AppNumber, refusal: Refusal) {
        self.log_a_refused_act(refusal);
        self.answer_an_act(from, AnswerToAnAct::Refused(told(refusal)));
    }

    fn carry_out(&mut self, from: AppNumber, (act, next): (Act, Trust)) {
        if let Act::Narrow(Narrowing::EndChannel(device)) = &act {
            self.end_the_channels_of(*device);
            self.answer_an_act(from, AnswerToAnAct::Accepted);
            return;
        }
        match direction_of(&act) {
            Direction::TakesTrustAway => {
                self.trust_becomes(next, Source::ThisComputer);
                match self.write_the_trust_down() {
                    Some(change) => {
                        self.acts.waits = Some(WaitsFor::TheDisk {
                            asked_by: from,
                            change,
                            offered: None,
                        });
                    }
                    None => self.answer_an_act(from, AnswerToAnAct::AcceptedAndNotSaved),
                }
            }
            Direction::GivesTrust => self.offer_to_the_disk(from, (act, &next)),
        }
    }

    fn offer_to_the_disk(&mut self, from: AppNumber, (act, next): (Act, &Trust)) {
        let Ok(bytes) = self.acts.bytes_of(next) else {
            self.refuse_an_act(from, Refusal::NotSaved);
            return;
        };
        self.acts.waits = Some(WaitsFor::TheDisk {
            asked_by: from,
            change: self.keeping.offer_trust(bytes.clone(), self.now),
            offered: Some(Box::new(Offered { act, bytes })),
        });
    }

    pub(super) fn write_the_trust_down(&mut self) -> Option<ChangeNumber> {
        let an_offer_waits = matches!(
            self.acts.waits,
            Some(WaitsFor::TheDisk {
                offered: Some(_),
                ..
            })
        );
        if an_offer_waits {
            self.acts.is_changed_since_the_offer = true;
            return None;
        }
        let trust = self.acts.trust.as_ref()?;
        let bytes = self
            .acts
            .bytes_of(trust)
            .inspect_err(|_| {
                self.log.write(Event::RequestFailed {
                    result: "trust-too-long",
                    error: None,
                });
            })
            .ok()?;
        Some(self.keeping.take_trust_away(bytes, self.now))
    }

    pub(super) fn trust_was_settled(&mut self, number: ChangeNumber, fate: Fate) {
        let settled = self.acts.waits.take_if(|waits| match waits {
            WaitsFor::TheDisk { change, .. } => *change == number,
            WaitsFor::TheKeys(_) | WaitsFor::NewKeys { .. } => false,
        });
        match settled {
            Some(WaitsFor::TheDisk {
                asked_by,
                offered: Some(offered),
                ..
            }) => self.an_offer_was_settled(asked_by, (&offered, fate)),
            Some(WaitsFor::TheDisk {
                asked_by,
                offered: None,
                ..
            }) => {
                let answer = match fate {
                    Fate::OnDisk => AnswerToAnAct::Accepted,
                    Fate::NotSaved | Fate::TakenBack => AnswerToAnAct::AcceptedAndNotSaved,
                };
                self.answer_an_act(asked_by, answer);
            }
            Some(WaitsFor::TheKeys(_) | WaitsFor::NewKeys { .. }) | None => {}
        }
    }

    fn an_offer_was_settled(&mut self, asked_by: AppNumber, (offered, fate): (&Offered, Fate)) {
        let moment = Moment {
            now: self.acts.seconds(),
            number_is_valid: true,
        };
        let next = match fate {
            Fate::OnDisk => self
                .acts
                .trust
                .as_ref()
                .map(|trust| trust.after(&offered.act, moment)),
            Fate::NotSaved | Fate::TakenBack => Some(Err(Refusal::NotSaved)),
        };
        match next {
            Some(Ok(next)) => {
                self.trust_becomes(next, Source::ThisComputer);
                self.answer_an_act(asked_by, AnswerToAnAct::Accepted);
            }
            Some(Err(refusal)) => self.refuse_an_act(asked_by, refusal),
            None => self.refuse_an_act(asked_by, Refusal::NotSigned),
        }
        self.write_down_what_changed_since(&offered.bytes, fate);
    }

    fn write_down_what_changed_since(&mut self, offered: &[u8], fate: Fate) {
        let present = self
            .acts
            .trust
            .as_ref()
            .and_then(|trust| self.acts.bytes_of(trust).ok());
        let is_what_the_disk_holds = match fate {
            Fate::OnDisk => present.as_deref() == Some(offered),
            Fate::NotSaved | Fate::TakenBack => !self.acts.is_changed_since_the_offer,
        };
        self.acts.is_changed_since_the_offer = false;
        if !is_what_the_disk_holds {
            self.write_the_trust_down();
        }
    }
}
