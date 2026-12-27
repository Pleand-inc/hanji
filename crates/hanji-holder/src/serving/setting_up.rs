use std::io;

use hanji_protocol::trust::{AnswerToSettingUp, OwnKeys as ToldOfTheKeys, SetUp, ToApp};
use hanji_system::{Aside, Standing};
use hanji_trust::{GroupKind, Trust};

use super::acts_on_trust::WaitsFor;
use super::apps::{AppNumber, Topic};
use super::engine::Engine;
use super::holder::Holder;
use super::reach::{NoReach, Reach};
use crate::log::Event;
use crate::trusting::{AccessEvent, KeysStand, NotMade, NotRead, OnDisk, OwnKeys, Removals};

#[derive(Debug)]
pub struct Looked {
    own: OwnKeys,
    stand: KeysStand,
}

pub type Made = Result<OwnKeys, NotMade>;

impl<E: Engine> Holder<E> {
    pub fn reaches_others_by(&mut self, reach: Reach) {
        self.channels.goes_by(reach.clocks);
        match OwnKeys::read_at(&self.acts.file_of_the_keys) {
            Ok(None) => {}
            Ok(Some(own)) => {
                let enclave = reach.enclave.clone();
                let looked = Aside::begin("keys", move || Looked {
                    stand: own.stand_with(&enclave),
                    own,
                });
                match looked {
                    Ok(looked) => self.acts.waits = Some(WaitsFor::TheKeys(looked)),
                    Err(cause) => self.log.write(Event::RequestFailed {
                        result: "keys-not-looked-at",
                        error: cause.of_the_system().map(Into::into),
                    }),
                }
            }
            Err(failure) => self.log.write(Event::RequestFailed {
                result: "keys-not-read",
                error: match &failure {
                    NotRead::Refused(cause) => Some(cause.into()),
                    NotRead::Unreadable(_) => None,
                },
            }),
        }
        self.acts.reach = Some(reach);
    }

    pub fn reaches_nobody(&mut self, cause: &NoReach) {
        self.log.write(Event::RequestFailed {
            result: cause.result(),
            error: None,
        });
    }

    pub fn keeps_the_enclave_that_is_there(&mut self, cause: &io::Error) {
        self.log.write(Event::RequestFailed {
            result: "enclave-not-replaced",
            error: Some(cause.into()),
        });
    }

    pub(super) fn hear_of_the_keys(&mut self) {
        match self.acts.waits.take() {
            Some(WaitsFor::TheKeys(looked)) => match looked.standing() {
                Standing::Working => self.acts.waits = Some(WaitsFor::TheKeys(looked)),
                Standing::Done(looked) => self.the_keys_stand(looked),
                Standing::Lost => self.log.write(Event::RequestFailed {
                    result: "keys-not-looked-at",
                    error: None,
                }),
            },
            Some(WaitsFor::NewKeys { asked_by, made }) => match made.standing() {
                Standing::Working => {
                    self.acts.waits = Some(WaitsFor::NewKeys { asked_by, made });
                }
                Standing::Done(made) => self.keys_were_made(asked_by, made),
                Standing::Lost => {
                    self.keys_were_not_made(asked_by, AnswerToSettingUp::NotMade);
                }
            },
            waits @ (Some(WaitsFor::TheDisk { .. }) | None) => self.acts.waits = waits,
        }
    }

    fn the_keys_stand(&mut self, looked: Looked) {
        match looked.stand {
            KeysStand::OnTheirComputer => self.holds(looked.own),
            KeysStand::OfAnotherComputer => {
                self.acts.told_of_the_keys = ToldOfTheKeys::OfAnotherComputer;
                self.acts.tell(Topic::OwnKeys);
                self.log.write(Event::RequestFailed {
                    result: "keys-of-another-computer",
                    error: None,
                });
            }
            KeysStand::NotKnown(_) => {
                self.log.write(Event::RequestFailed {
                    result: "enclave-did-not-answer",
                    error: None,
                });
                self.holds(looked.own);
            }
        }
    }

    fn holds(&mut self, own: OwnKeys) {
        let on_disk = std::mem::take(&mut self.acts.on_disk);
        let found = if on_disk.is_empty() {
            OnDisk::default()
        } else {
            OnDisk::read(&on_disk).unwrap_or_else(|_| {
                self.log.write(Event::RequestFailed {
                    result: "trust-not-read",
                    error: None,
                });
                OnDisk::default()
            })
        };
        let (trust, removals) = found.trust_of(own.public);
        self.are_in_force(own, (trust, removals));
    }

    fn are_in_force(&mut self, own: OwnKeys, (trust, removals): (Trust, Removals)) {
        let is_open = trust.list().is_open_to_others();
        self.acts.told_of_the_keys = ToldOfTheKeys::Made(own.public.to_bytes());
        self.channels.answers_as(&own);
        self.acts.own = Some(own);
        self.acts.trust = Some(trust);
        self.acts.removals = removals;
        self.is_open_to_other_devices(is_open);
        for topic in Topic::ALL {
            self.acts.tell(topic);
        }
    }

    pub(super) fn set_up(&mut self, from: AppNumber, asked: SetUp) {
        if self.is_in_a_group() && !asked.gives_up_its_groups {
            self.keys_were_not_made(from, AnswerToSettingUp::WouldLeaveItsGroups);
            return;
        }
        let path = self.acts.file_of_the_keys.clone();
        let made = self.acts.reach.as_ref().and_then(|reach| {
            let enclave = reach.enclave.clone();
            Aside::begin("new keys", move || OwnKeys::make(&enclave, &path)).ok()
        });
        match made {
            Some(made) => {
                self.acts.waits = Some(WaitsFor::NewKeys {
                    asked_by: from,
                    made,
                });
            }
            None => self.keys_were_not_made(from, AnswerToSettingUp::NotMade),
        }
    }

    fn is_in_a_group(&self) -> bool {
        self.acts.trust.as_ref().is_some_and(|trust| {
            [GroupKind::Personal, GroupKind::Organisation]
                .into_iter()
                .filter_map(|kind| trust.record(kind))
                .any(|record| record.removal_of(trust.own_identity()).is_none())
        })
    }

    fn keys_were_not_made(&mut self, asked_by: AppNumber, answer: AnswerToSettingUp) {
        self.answer_the_app(asked_by, &ToApp::AnswerToSettingUp(answer));
    }

    fn keys_were_made(&mut self, asked_by: AppNumber, made: Made) {
        match made {
            Ok(own) => {
                self.leave_every_group();
                let trust = Trust::of_a_new_device(own.public);
                self.are_in_force(own, (trust, Removals::default()));
                self.write_the_trust_down();
                self.log_of_this_computer(AccessEvent::KeysMade, "a person set up remote access");
                self.answer_the_app(asked_by, &ToApp::AnswerToSettingUp(AnswerToSettingUp::Done));
            }
            Err(NotMade::NoSecureEnclave) => {
                self.keys_were_not_made(asked_by, AnswerToSettingUp::NoSecureEnclave);
            }
            Err(
                NotMade::ByTheEnclave(_)
                | NotMade::NoChannelKey(_)
                | NotMade::Unreadable(_)
                | NotMade::NotWritten(_),
            ) => {
                self.log.write(Event::RequestFailed {
                    result: "keys-not-made",
                    error: None,
                });
                self.keys_were_not_made(asked_by, AnswerToSettingUp::NotMade);
            }
        }
    }
}
