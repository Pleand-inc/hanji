use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::first::HolderNumber;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::{Numbering, RequestNumber, TerminalNumber};
use hanji_protocol::purpose::Purpose;
use hanji_protocol::viewer::{FromViewer, ReadHistory};

use crate::holder::line::first_message;
use crate::holder::link::{Cause, Happened};
use crate::holder::sent::{Sent, has_the_request};
use crate::holder::wire::Incoming;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    WaitsForTheChannel(Cause),
    WaitsForTheFirstAnswer(Cause),
    Attached,
}

#[derive(Debug)]
pub struct Far {
    version: String,
    stage: Stage,
    incoming: Incoming,
    outgoing: Vec<u8>,
    sent: Sent,
    waiting: Vec<FromViewer>,
    last_request: u64,
    holder: Option<HolderNumber>,
    has_sent_input: bool,
    refused: Option<Reason>,
}

impl Far {
    #[must_use]
    pub fn of(version: &str) -> Self {
        Self {
            version: version.to_owned(),
            stage: Stage::WaitsForTheChannel(Cause::AskedFor),
            incoming: Incoming::default(),
            outgoing: Vec::new(),
            sent: Sent::default(),
            waiting: Vec::new(),
            last_request: 0,
            holder: None,
            has_sent_input: false,
            refused: None,
        }
    }

    pub fn why_it_was_refused(&mut self) -> Option<Reason> {
        self.refused.take()
    }

    #[must_use]
    pub fn is_attached(&self) -> bool {
        self.stage == Stage::Attached
    }

    #[must_use]
    pub fn takes_input(&self) -> bool {
        match self.stage {
            Stage::Attached => true,
            Stage::WaitsForTheChannel(cause) | Stage::WaitsForTheFirstAnswer(cause) => {
                cause == Cause::Handover
            }
        }
    }

    pub fn next_request(&mut self) -> RequestNumber {
        self.last_request += 1;
        RequestNumber(self.last_request)
    }

    pub fn send(&mut self, message: FromViewer) {
        if !self.takes_input() {
            return;
        }
        if !self.is_attached() {
            self.waiting.push(message);
            return;
        }
        match message.to_bytes() {
            Ok(bytes) => {
                self.outgoing.extend(bytes);
                self.has_sent_input |= matches!(message, FromViewer::Input(_));
                self.sent.keep(message);
            }
            Err(cause) => eprintln!("hanji-app: a message was not written: {cause}"),
        }
        if self.sent.has_to_ask_what_was_handled() {
            let request = self.next_request();
            self.send(FromViewer::ReadHistory(ReadHistory {
                request,
                terminal: TerminalNumber(0),
                numbering: Numbering(0),
                first_row: 0,
                count: 0,
            }));
        }
    }

    #[must_use]
    pub fn sends_later(&self, request: RequestNumber) -> bool {
        has_the_request(&self.waiting, request)
    }

    pub fn send_what_waits(&mut self) {
        for message in std::mem::take(&mut self.waiting) {
            self.send(message);
        }
    }

    pub fn bytes_for_the_channel(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.outgoing)
    }

    #[must_use]
    pub fn may_go_over(&self) -> bool {
        self.is_attached()
            && self.outgoing.is_empty()
            && self.incoming.is_between_two_messages()
            && !self.sent.waits_for_an_answer()
    }

    pub fn the_channel_is_open(&mut self) {
        let cause = match self.stage {
            Stage::WaitsForTheChannel(cause) | Stage::WaitsForTheFirstAnswer(cause) => cause,
            Stage::Attached => Cause::Handover,
        };
        self.incoming = Incoming::default();
        match first_message((Purpose::Attach, &self.version)) {
            Ok(bytes) => {
                self.outgoing = bytes;
                self.stage = Stage::WaitsForTheFirstAnswer(cause);
            }
            Err(cause) => eprintln!("hanji-app: a message was not written: {cause}"),
        }
    }

    pub fn goes_over(&mut self) {
        self.sent = Sent::default();
        self.stage = Stage::WaitsForTheChannel(Cause::Handover);
    }

    pub fn the_channel_is_gone(&mut self) -> Vec<Happened> {
        let was_there = self.takes_input();
        let is_a_handover = self.stage == Stage::WaitsForTheChannel(Cause::Handover);
        self.incoming = Incoming::default();
        self.outgoing.clear();
        if is_a_handover {
            return Vec::new();
        }
        self.sent = Sent::default();
        self.waiting.clear();
        self.stage = Stage::WaitsForTheChannel(Cause::Loss);
        was_there.then_some(Happened::Lost).into_iter().collect()
    }

    pub fn may_have_lost_input(&mut self) -> bool {
        std::mem::take(&mut self.has_sent_input)
    }

    pub fn note_that_the_handover_failed(&mut self) -> Vec<Happened> {
        if self.stage != Stage::WaitsForTheChannel(Cause::Handover) {
            return Vec::new();
        }
        self.stage = Stage::WaitsForTheChannel(Cause::Loss);
        self.waiting.clear();
        vec![Happened::Lost]
    }

    pub fn hear(&mut self, bytes: &[u8]) -> Vec<Happened> {
        self.incoming.came(bytes);
        let mut happened = Vec::new();
        loop {
            match self.incoming.next(FromHolder::read) {
                Ok(None) => return happened,
                Ok(Some(told)) => self.take(told, &mut happened),
                Err(cause) => {
                    eprintln!("hanji-app: a message of the holder was not understood: {cause}");
                    self.incoming = Incoming::default();
                    return happened;
                }
            }
        }
    }

    fn take(&mut self, told: FromHolder, happened: &mut Vec<Happened>) {
        match (self.stage, told) {
            (Stage::WaitsForTheFirstAnswer(cause), FromHolder::FirstAnswer(answer)) => {
                let is_another_holder = self.holder != Some(answer.number_of_the_holder);
                self.holder = Some(answer.number_of_the_holder);
                self.stage = Stage::Attached;
                self.has_sent_input = false;
                if is_another_holder {
                    self.waiting.clear();
                }
                happened.push(Happened::Attached {
                    cause,
                    is_another_holder,
                });
            }
            (_, FromHolder::Closing(closing)) => self.take_the_closing(&closing, happened),
            (Stage::Attached, told) => {
                self.note_what_was_answered(&told);
                happened.push(Happened::Told(told));
            }
            (Stage::WaitsForTheChannel(_) | Stage::WaitsForTheFirstAnswer(_), _) => {}
        }
    }

    fn take_the_closing(&mut self, closing: &Closing, happened: &mut Vec<Happened>) {
        if closing.reason == Reason::HandedOver {
            let sent = std::mem::take(&mut self.sent);
            self.waiting = sent.left_after(closing.handled_messages);
            self.outgoing.clear();
            self.stage = Stage::WaitsForTheChannel(Cause::Handover);
            happened.push(Happened::HandedOver);
        } else {
            eprintln!("hanji-app: the holder closed the line: {}", closing.reason);
            self.refused = Some(closing.reason.clone());
        }
    }

    fn note_what_was_answered(&mut self, told: &FromHolder) {
        let request = match told {
            FromHolder::Answer(answer) => answer.request,
            FromHolder::History(history) => history.request,
            FromHolder::FirstAnswer(_)
            | FromHolder::Tabs(_)
            | FromHolder::Terminal(_)
            | FromHolder::TerminalInADistribution(_)
            | FromHolder::Bell(_)
            | FromHolder::Clipboard(_)
            | FromHolder::Screen(_)
            | FromHolder::InputRefused(_)
            | FromHolder::SizeRefused(_)
            | FromHolder::Records(_)
            | FromHolder::Closing(_) => return,
        };
        self.sent.note_the_answer_to(request);
    }
}
