use hanji_channel::{EndReason, MILLISECONDS_OF_AN_OPENING};
use hanji_holder::carrier::Waits;

use crate::others::call::{Call, CallEvent, Called};
use crate::others::news::FromHeld;
use crate::others::signer::Signer;
use crate::others::why_not::WhyNot;

const NEVER: u64 = u64::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AfterACut {
    Ends,
    OpensAgain,
}

#[derive(Debug)]
pub struct Held {
    pub call: Call,
    pub next: Option<Call>,
    goes_over: bool,
    after_a_cut: AfterACut,
    is_ended: bool,
    lacks_an_acknowledgement: bool,
    waits: Waits,
    opened_at: Option<u64>,
    opens_again_at: Option<u64>,
}

impl Held {
    #[must_use]
    pub fn chosen(called: Called, now: u64) -> Self {
        Self {
            call: Call::to(called, now.saturating_add(MILLISECONDS_OF_AN_OPENING)),
            next: None,
            goes_over: false,
            after_a_cut: AfterACut::Ends,
            is_ended: false,
            lacks_an_acknowledgement: false,
            waits: Waits::default(),
            opened_at: None,
            opens_again_at: None,
        }
    }

    #[must_use]
    pub const fn called(&self) -> &Called {
        self.call.called()
    }

    #[must_use]
    pub const fn is_ended(&self) -> bool {
        self.is_ended
    }

    pub fn calls_mut(&mut self) -> impl Iterator<Item = &mut Call> {
        std::iter::once(&mut self.call).chain(&mut self.next)
    }

    pub fn calls(&self) -> impl Iterator<Item = &Call> {
        std::iter::once(&self.call).chain(&self.next)
    }

    fn note_what_is_on_the_way(&mut self) {
        if let Some(frames) = self.call.frames_on_the_way() {
            self.lacks_an_acknowledgement = frames > 0;
        }
    }

    #[must_use]
    pub const fn lacks_an_acknowledgement(&self) -> bool {
        self.lacks_an_acknowledgement
    }

    pub fn is_the_one_to_keep(&mut self) {
        self.after_a_cut = AfterACut::OpensAgain;
    }

    pub fn try_at_once(&mut self, now: u64) {
        self.waits.set_back();
        if self.opens_again_at.is_some() {
            self.opens_again_at = Some(now);
        }
    }

    pub fn open_again(&mut self) {
        self.is_ended = false;
        self.next = None;
        self.goes_over = false;
        self.opens_again_at = None;
        self.call = Call::to(self.called().clone(), NEVER);
    }

    #[must_use]
    pub fn is_kept(&self) -> bool {
        self.after_a_cut == AfterACut::OpensAgain
    }

    pub fn waits_for_another_relay(&mut self) {
        self.note_what_is_on_the_way();
        self.waits.set_back();
        self.opened_at = None;
        self.open_again();
    }

    #[must_use]
    pub fn has_to_go_over(&self) -> bool {
        !self.goes_over && self.next.as_ref().is_some_and(Call::is_open)
    }

    pub fn go_over(&mut self) {
        self.goes_over = true;
        self.call.end(EndReason::HandedOver);
    }

    pub fn end(&mut self, reason: EndReason) {
        self.is_ended = true;
        self.opens_again_at = None;
        for call in self.calls_mut() {
            call.end(reason);
        }
    }

    #[must_use]
    pub fn is_gone(&self) -> bool {
        self.is_ended && self.calls().all(Call::is_over)
    }

    pub fn the_way_is_there(&mut self, signer: &Signer, now: u64) {
        for call in self.calls_mut() {
            call.the_way_is_there(signer, now);
        }
    }

    pub fn the_way_is_cut(&mut self, why: WhyNot, now: u64) -> Vec<FromHeld> {
        self.next = None;
        self.goes_over = false;
        self.note_what_is_on_the_way();
        if self.after_a_cut == AfterACut::OpensAgain && self.call.waits_for_the_way() {
            return vec![FromHeld::IsCut(Some(why))];
        }
        let events = self.call.the_way_is_cut(why);
        let mut told = self.take(events, now);
        for one in &mut told {
            if *one == FromHeld::IsCut(None) {
                *one = FromHeld::IsCut(Some(why));
            }
        }
        told
    }

    pub fn is_not_connected(&mut self, now: u64) -> Vec<FromHeld> {
        self.next = None;
        self.goes_over = false;
        self.note_what_is_on_the_way();
        let events = self.call.is_not_connected();
        self.take(events, now)
    }

    pub fn receive(&mut self, bytes: &[u8], now: u64) -> Vec<FromHeld> {
        let of_the_next = self
            .next
            .as_mut()
            .map_or_default(|next| next.receive(bytes, now));
        self.take_from_the_next(&of_the_next);
        self.note_what_is_on_the_way();
        let events = self.call.receive(bytes, now);
        self.take(events, now)
    }

    pub fn advance(&mut self, signer: &Signer, now: u64) -> Vec<FromHeld> {
        if self.opens_again_at.is_some_and(|at| now >= at) {
            self.open_again();
        }
        let of_the_next = self
            .next
            .as_mut()
            .map_or_default(|next| next.advance(signer, now));
        self.take_from_the_next(&of_the_next);
        self.note_what_is_on_the_way();
        let events = self.call.advance(signer, now);
        let mut told = self.take(events, now);
        if self.goes_over && self.call.is_over() {
            self.goes_over = false;
            if let Some(next) = self.next.take() {
                self.call = next;
                self.opened_at = Some(now);
                told.push(FromHeld::IsOpen);
            }
        }
        told
    }

    fn take_from_the_next(&mut self, events: &[CallEvent]) {
        let is_no_use = events.iter().any(|event| match event {
            CallEvent::NotOpened(_) | CallEvent::Ended(_) | CallEvent::Cut => true,
            CallEvent::IsOpen
            | CallEvent::Came(_)
            | CallEvent::Statements(_)
            | CallEvent::OpenTheNext => false,
        });
        if is_no_use {
            self.next = None;
        }
    }

    fn take(&mut self, events: Vec<CallEvent>, now: u64) -> Vec<FromHeld> {
        let mut told = Vec::new();
        for event in events {
            match event {
                CallEvent::IsOpen => {
                    self.opened_at = Some(now);
                    told.push(FromHeld::IsOpen);
                }
                CallEvent::Came(bytes) => told.push(FromHeld::Came(bytes)),
                CallEvent::Statements(statements) => told.push(FromHeld::Statements(statements)),
                CallEvent::OpenTheNext => {
                    let gives_up_at = now.saturating_add(MILLISECONDS_OF_AN_OPENING);
                    self.next = Some(Call::to(self.called().clone(), gives_up_at));
                }
                CallEvent::NotOpened(why) => told.push(self.did_not_open(why, now)),
                CallEvent::Cut => told.push(self.is_cut(now)),
                CallEvent::Ended(reason) => told.push(self.was_ended(reason, now)),
            }
        }
        told
    }

    fn did_not_open(&mut self, why: WhyNot, now: u64) -> FromHeld {
        if self.after_a_cut == AfterACut::Ends {
            self.is_ended = true;
            return FromHeld::IsEnded(why);
        }
        let wait = self.waits.after_a_failed_attempt();
        self.opens_again_at = Some(now.saturating_add(wait));
        FromHeld::IsCut(Some(why))
    }

    fn is_cut(&mut self, now: u64) -> FromHeld {
        if self.after_a_cut == AfterACut::Ends {
            self.is_ended = true;
            return FromHeld::IsEnded(WhyNot::NotConnected);
        }
        let held_for = self
            .opened_at
            .take()
            .map_or(0, |opened| now.saturating_sub(opened));
        let wait = self.waits.after_a_connection_of(held_for);
        self.opens_again_at = Some(now.saturating_add(wait));
        FromHeld::IsCut(None)
    }

    fn was_ended(&mut self, reason: EndReason, now: u64) -> FromHeld {
        if let Some(why) = WhyNot::of_an_end(reason) {
            self.is_ended = true;
            return FromHeld::IsEnded(why);
        }
        if reason == EndReason::HandedOver && self.after_a_cut == AfterACut::OpensAgain {
            self.opens_again_at = Some(now);
            return FromHeld::IsHandedOver;
        }
        self.is_cut(now)
    }

    #[must_use]
    pub const fn opens_again_at(&self) -> Option<u64> {
        self.opens_again_at
    }
}
