use std::fmt;

use hanji_channel::{
    Carried, ChannelNumber, Envelope, KnownRequest, Message, ProvenOpening, Request,
    refusal_of_another_version,
};
use hanji_system::{Aside, Endpoint, Standing};
use hanji_trust::{Answer, DeviceId, GroupId, GroupKind, Signature, Statement, Trust, Way};

use super::engine::Engine;
use super::holder::Holder;
use super::open_channel::OpenChannel;
use super::relaying::Signed;
use crate::log::Event;
use crate::tabs::ConnectionNumber;
use crate::trusting::AccessEvent;

const MOST_SIGNATURES_AT_ONCE: usize = 8;

pub struct Proving {
    opening: ProvenOpening,
    pub signed: Aside<Signed>,
}

impl fmt::Debug for Proving {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Proving")
            .field("call", self.opening.call())
            .finish_non_exhaustive()
    }
}

impl Proving {
    pub const fn number(&self) -> ChannelNumber {
        self.opening.call().number
    }
}

fn statements_for(trust: &Trust, device: DeviceId) -> Vec<Statement> {
    [GroupKind::Personal, GroupKind::Organization]
        .into_iter()
        .filter_map(|kind| trust.record(kind))
        .filter(|record| record.card_of(device).is_some())
        .flat_map(hanji_trust::Record::to_give)
        .collect()
}

impl<E: Engine> Holder<E> {
    pub(super) fn sign_as_this_device(&mut self, text: Vec<u8>) -> Option<Aside<Signed>> {
        let own = self.acts.own.as_ref()?;
        let enclave = self.acts.reach.as_ref()?.enclave.clone();
        let key = own.wrapped_device_key.clone();
        Aside::begin("signature", move || enclave.sign(&key, &text))
            .inspect_err(|cause| {
                self.log.write(Event::RequestFailed {
                    result: "signature-not-begun",
                    error: cause.of_the_system().map(Into::into),
                });
            })
            .ok()
    }

    pub(super) fn signature_was_not_made(&mut self) {
        self.log.write(Event::RequestFailed {
            result: "signature-not-made",
            error: None,
        });
    }

    pub(super) fn answer_to_a_device(&self, way: Way) -> Answer {
        self.acts.trust.as_ref().map_or(Answer::Nothing, |trust| {
            trust.answer_to(way, self.acts.seconds())
        })
    }

    pub(super) fn hear_a_device(&mut self, (group, device): (GroupId, DeviceId), content: &[u8]) {
        let way = Way { group, device };
        match Message::read(content) {
            Ok(Message::Request(request)) => self.hear_a_request(way, request),
            Ok(Message::RequestOfAnotherVersion { number, .. }) => {
                self.hear_a_request_of_another_version(way, number);
            }
            Ok(Message::Frame(frame)) => self.hear_a_frame(way, &frame),
            Ok(Message::NotOpen(number)) => {
                if self.channels.is_open_for(way, number) {
                    self.a_channel_is_lost(number);
                }
            }
            Ok(Message::Answer(_) | Message::Refused(..)) | Err(_) => {}
        }
    }

    fn send_to_a_device(&mut self, way: Way, message: Vec<u8>) {
        if let Some(relay) = self.channels.relays.get_mut(&way.group) {
            relay.put(&Envelope::ToAMember(way.device, message));
        }
    }

    fn hear_a_request_of_another_version(&mut self, way: Way, number: ChannelNumber) {
        match self.answer_to_a_device(way) {
            Answer::Open | Answer::NotLetIn | Answer::NotAMember => {
                self.send_to_a_device(way, refusal_of_another_version(number));
                self.log_a_refused_channel(way.device, "another version");
            }
            Answer::Nothing => self.log_a_refused_channel(way.device, "not open to it"),
        }
    }

    fn hear_a_request(&mut self, way: Way, request: Request) {
        let now = self.acts.milliseconds();
        let number = request.call.number;
        let is_of_this_way = request.call.asking == way.device && request.call.group == way.group;
        if !is_of_this_way || self.channels.uses(number) {
            return;
        }
        if self.answer_to_a_device(way) == Answer::Nothing {
            self.log_a_refused_channel(way.device, "not open to it");
            return;
        }
        let known = self
            .acts
            .trust
            .as_ref()
            .and_then(|trust| trust.card_on(way))
            .and_then(|card| KnownRequest::of(request, card));
        let Some((known, openings)) = known.zip(self.channels.openings.as_mut()) else {
            return;
        };
        let answer = openings.take_a_request(&known, now);
        let is_held = openings.holds(number);
        if let Some(answer) = answer {
            self.send_to_a_device(way, answer);
            if !is_held {
                self.log_a_refused_channel(way.device, "too many openings");
            }
        } else {
            self.log_a_refused_channel(way.device, "request not valid");
        }
    }

    fn hear_a_frame(&mut self, way: Way, frame: &Carried) {
        if self.channels.is_open_for(way, frame.number) {
            self.take_a_frame(frame);
        } else if self
            .channels
            .openings
            .as_ref()
            .is_some_and(|openings| openings.holds(frame.number))
        {
            self.take_a_proof(way, frame);
        } else if !self.channels.uses(frame.number) {
            self.answer_a_stray(way, frame.number);
        }
    }

    fn answer_a_stray(&mut self, way: Way, number: ChannelNumber) {
        let is_a_member = self
            .acts
            .trust
            .as_ref()
            .and_then(|trust| trust.record_of(way.group))
            .is_some_and(|record| record.admits(way.device, self.acts.seconds()));
        if !is_a_member {
            return;
        }
        let moment = (number, self.acts.milliseconds());
        if let Some(answer) = self.channels.strays.answer_to_a_member(way.device, moment) {
            self.send_to_a_device(way, answer);
        }
    }

    fn take_a_proof(&mut self, way: Way, frame: &Carried) {
        let now = self.acts.milliseconds();
        let opening = self
            .channels
            .openings
            .as_mut()
            .and_then(|openings| openings.take_a_proof(frame, now))
            .filter(|opening| {
                opening.call().asking == way.device && opening.call().group == way.group
            });
        let Some(opening) = opening else {
            self.log_a_refused_channel(way.device, "keys not proven");
            return;
        };
        if self.channels.proving.len() >= MOST_SIGNATURES_AT_ONCE {
            self.log_a_refused_channel(way.device, "too many openings");
            return;
        }
        if let Some(signed) = self.sign_as_this_device(opening.text_to_sign()) {
            self.channels.proving.push(Proving { opening, signed });
        }
    }

    pub(super) fn hear_the_signatures(&mut self) {
        for proving in std::mem::take(&mut self.channels.proving) {
            match proving.signed.standing() {
                Standing::Working => self.channels.proving.push(proving),
                Standing::Done(Ok(signature)) => {
                    self.answer_an_opening(proving.opening, &Signature::from_bytes(signature));
                }
                Standing::Done(Err(_)) | Standing::Lost => self.signature_was_not_made(),
            }
        }
    }

    fn answer_an_opening(&mut self, opening: ProvenOpening, signature: &Signature) {
        let way = Way {
            group: opening.call().group,
            device: opening.call().asking,
        };
        let refusal = match self.answer_to_a_device(way) {
            Answer::Open => {
                self.open(way, (opening, signature));
                return;
            }
            Answer::NotLetIn => {
                self.log_a_refused_channel(way.device, "not let in");
                opening.refuse_as_not_let_in(signature)
            }
            Answer::NotAMember => {
                self.log_a_refused_channel(way.device, "not a member");
                opening.refuse_as_not_a_member(signature)
            }
            Answer::Nothing => {
                self.log_a_refused_channel(way.device, "not open to it");
                return;
            }
        };
        match refusal {
            Ok(refusal) => self.send_to_a_device(way, refusal),
            Err(_) => self.a_frame_was_not_sealed(),
        }
    }

    pub(super) fn a_frame_was_not_sealed(&mut self) {
        self.log.write(Event::RequestFailed {
            result: "frame-not-sealed",
            error: None,
        });
    }

    fn viewer_for_a_channel(&mut self) -> Option<(Endpoint, ConnectionNumber)> {
        match Endpoint::pair() {
            Ok((kept, given)) => self.channel_opened(given).map(|viewer| (kept, viewer)),
            Err(cause) => {
                self.log.write(Event::RequestFailed {
                    result: "channel-not-joined",
                    error: cause.of_the_system().map(Into::into),
                });
                None
            }
        }
    }

    fn open(&mut self, way: Way, (opening, signature): (ProvenOpening, &Signature)) {
        let Ok((channel, answer)) = opening.open(signature, self.acts.milliseconds()) else {
            self.a_frame_was_not_sealed();
            return;
        };
        let Some(viewer) = self.viewer_for_a_channel() else {
            self.log_a_refused_channel(way.device, "no room for another viewer");
            return;
        };
        self.send_to_a_device(way, answer);
        let number = channel.call().number;
        let mut channel = OpenChannel::of_a_viewer(channel, viewer, self.now);
        if let Some(trust) = &self.acts.trust {
            channel.give(&statements_for(trust, way.device));
        }
        self.channels.open.insert(number, channel);
        self.log_access(
            AccessEvent::ChannelOpened,
            (way.device, "its keys were proven"),
        );
    }
}
