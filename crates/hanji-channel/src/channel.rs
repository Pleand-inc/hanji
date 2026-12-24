use crate::acknowledging::Acknowledging;
use crate::failure::Failure;
use crate::frame::{EndReason, Frame};
use crate::message::{Call, Carried, Message};
use crate::noise::{Line, MOST_BYTES_OF_A_SEALED_FRAME, Side};
use crate::sending::{MOST_BYTES_OF_A_CONTENT, Sending};
use hanji_trust::{Statement, packed, statements_in};

const MILLISECONDS_OF_A_CHANNEL: u64 = 86_400_000;
const MILLISECONDS_BEFORE_ITS_END_TO_OPEN_THE_NEXT: u64 = 60_000;
const MILLISECONDS_OF_SILENCE_BEFORE_AN_EMPTY_FRAME: u64 = 15_000;
const MILLISECONDS_OF_SILENCE_THAT_ARE_A_CUT: u64 = 45_000;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ChannelEvent {
    Data(Vec<u8>),
    Statements(Vec<Statement>),
    OpenTheNext,
    Ended(EndReason),
    Cut,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Allowance {
    EveryFrame,
    AcknowledgementsAlone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Ending(EndReason),
    Over,
}

pub struct Channel {
    call: Call,
    side: Side,
    line: Line,
    state: State,
    opened_at: u64,
    heard_at: u64,
    sent_at: u64,
    has_asked_for_the_next: bool,
    sending: Sending,
    acknowledging: Acknowledging,
}

impl Channel {
    pub(crate) fn opened(line: Line, (call, side): (Call, Side), now: u64) -> Self {
        Self {
            call,
            side,
            line,
            state: State::Open,
            opened_at: now,
            heard_at: now,
            sent_at: now,
            has_asked_for_the_next: false,
            sending: Sending::on(side),
            acknowledging: Acknowledging::default(),
        }
    }

    #[must_use]
    pub const fn call(&self) -> &Call {
        &self.call
    }

    #[must_use]
    pub fn is_over(&self) -> bool {
        self.state == State::Over
    }

    pub fn write(&mut self, bytes: &[u8]) {
        if self.state == State::Open {
            self.sending.write(bytes);
        }
    }

    pub fn give(&mut self, statements: &[Statement]) {
        if self.state == State::Open {
            self.sending
                .give(packed(statements, MOST_BYTES_OF_A_CONTENT));
        }
    }

    pub fn handled(&mut self, bytes: usize, now: u64) {
        self.acknowledging.handled(bytes, now);
    }

    #[must_use]
    pub fn bytes_not_sent(&self) -> usize {
        self.sending.bytes_not_sent()
    }

    #[must_use]
    pub fn frames_on_the_way(&self) -> usize {
        self.sending.count_on_the_way()
    }

    pub fn end(&mut self, reason: EndReason) {
        if self.state == State::Open {
            if !reason.waits_for_what_was_written() {
                self.sending.drop_what_was_written();
            }
            self.state = State::Ending(reason);
        }
    }

    pub fn lost(&mut self) -> Vec<ChannelEvent> {
        match std::mem::replace(&mut self.state, State::Over) {
            State::Open => vec![ChannelEvent::Cut],
            State::Ending(_) | State::Over => Vec::new(),
        }
    }

    fn end_at_once(&mut self, reason: EndReason) -> Vec<ChannelEvent> {
        self.sending.drop_what_was_written();
        match std::mem::replace(&mut self.state, State::Ending(reason)) {
            State::Open => vec![ChannelEvent::Ended(reason)],
            State::Ending(_) => Vec::new(),
            State::Over => {
                self.state = State::Over;
                Vec::new()
            }
        }
    }

    pub fn tick(&mut self, now: u64) -> Vec<ChannelEvent> {
        if self.state == State::Over {
            return Vec::new();
        }
        if now >= self.is_silent_at() {
            return self.lost();
        }
        if now >= self.ends_at() {
            return self.end_at_once(EndReason::Age);
        }
        if self.asks_for_the_next_at().is_some_and(|at| now >= at) {
            self.has_asked_for_the_next = true;
            return vec![ChannelEvent::OpenTheNext];
        }
        Vec::new()
    }

    const fn ends_at(&self) -> u64 {
        self.opened_at.saturating_add(MILLISECONDS_OF_A_CHANNEL)
    }

    fn asks_for_the_next_at(&self) -> Option<u64> {
        let asks =
            self.state == State::Open && self.side == Side::Asking && !self.has_asked_for_the_next;
        asks.then_some(
            self.ends_at()
                .saturating_sub(MILLISECONDS_BEFORE_ITS_END_TO_OPEN_THE_NEXT),
        )
    }

    fn is_silent_at(&self) -> u64 {
        self.sending
            .oldest_was_sent_at()
            .map_or(self.heard_at, |sent_at| sent_at.min(self.heard_at))
            .saturating_add(MILLISECONDS_OF_SILENCE_THAT_ARE_A_CUT)
    }

    fn says_that_it_lives_at(&self) -> Option<u64> {
        self.sending.has_room_for(0).then_some(
            self.sent_at
                .saturating_add(MILLISECONDS_OF_SILENCE_BEFORE_AN_EMPTY_FRAME),
        )
    }

    #[must_use]
    pub fn acts_next_at(&self, allowance: Allowance) -> Option<u64> {
        let of_what_is_acknowledged = match allowance {
            Allowance::AcknowledgementsAlone => None,
            Allowance::EveryFrame => [
                self.says_that_it_lives_at(),
                self.sending.statements_may_go_at(),
                self.sending.data_may_go_at(),
            ]
            .into_iter()
            .flatten()
            .min(),
        };
        match self.state {
            State::Over => None,
            State::Ending(_) if self.sending.bytes_not_sent() == 0 => Some(0),
            State::Open | State::Ending(_) => [
                Some(self.is_silent_at()),
                Some(self.ends_at()),
                self.asks_for_the_next_at(),
                self.acknowledging.is_due_at(),
                of_what_is_acknowledged,
            ]
            .into_iter()
            .flatten()
            .min(),
        }
    }

    pub fn next_frame(
        &mut self,
        allowance: Allowance,
        now: u64,
    ) -> Result<Option<Vec<u8>>, Failure> {
        let Some(frame) = self.choose(allowance, now) else {
            return Ok(None);
        };
        let content = self.line.seal(&frame.to_bytes())?;
        if frame.is_acknowledged() {
            self.sending.went(content.len(), now);
        }
        self.sent_at = now;
        if matches!(frame, Frame::End(_)) {
            self.state = State::Over;
        }
        let message = Message::Frame(Carried {
            number: self.call.number,
            content,
        });
        Ok(Some(message.to_bytes()))
    }

    fn choose(&mut self, allowance: Allowance, now: u64) -> Option<Frame> {
        match self.state {
            State::Over => return None,
            State::Ending(reason) if self.sending.bytes_not_sent() == 0 => {
                return Some(Frame::End(reason));
            }
            State::Open | State::Ending(_) => {}
        }
        if self.acknowledging.is_due_at().is_some_and(|due| now >= due) {
            return Some(Frame::Acknowledgement(self.acknowledging.tell()));
        }
        match allowance {
            Allowance::AcknowledgementsAlone => None,
            Allowance::EveryFrame => self
                .sending
                .next_statements()
                .map(Frame::Statements)
                .or_else(|| self.sending.next_data(now).map(Frame::Data))
                .or_else(|| {
                    self.says_that_it_lives_at()
                        .filter(|at| now >= *at)
                        .map(|_| Frame::Alive)
                }),
        }
    }

    pub fn receive(&mut self, content: &[u8], now: u64) -> Vec<ChannelEvent> {
        if self.state == State::Over {
            return Vec::new();
        }
        if content.len() > MOST_BYTES_OF_A_SEALED_FRAME {
            return self.end_at_once(EndReason::FrameTooLarge);
        }
        let Some(plain) = self.line.open(content) else {
            return self.end_at_once(EndReason::FrameNotAuthentic);
        };
        self.heard_at = now;
        match (Frame::read(&plain), self.state) {
            (Ok(Frame::Acknowledgement(count)), _) if self.sending.acknowledge(count) => Vec::new(),
            (Ok(Frame::End(reason)), State::Open) => {
                self.state = State::Over;
                vec![ChannelEvent::Ended(reason)]
            }
            (Ok(Frame::End(_)), State::Ending(_) | State::Over) => {
                self.state = State::Over;
                Vec::new()
            }
            (
                Ok(Frame::Data(_) | Frame::Statements(_) | Frame::Alive),
                State::Ending(_) | State::Over,
            ) => Vec::new(),
            (Ok(Frame::Data(bytes)), State::Open) => {
                self.acknowledging.came(bytes.len(), now);
                vec![ChannelEvent::Data(bytes)]
            }
            (Ok(Frame::Statements(bytes)), State::Open) => {
                self.acknowledging.came(0, now);
                vec![ChannelEvent::Statements(statements_in(&bytes))]
            }
            (Ok(Frame::Alive), State::Open) => {
                self.acknowledging.came(0, now);
                Vec::new()
            }
            (Ok(Frame::Acknowledgement(_) | Frame::Proof(_)) | Err(_), _) => {
                self.end_at_once(EndReason::FrameNotAuthentic)
            }
        }
    }
}
