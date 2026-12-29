use std::collections::VecDeque;

use hanji_protocol::kind::KindFromViewer;
use hanji_protocol::numbers::RequestNumber;
use hanji_protocol::viewer::FromViewer;

const MOST_MESSAGES_WITHOUT_AN_ANSWER: usize = 1_024;

#[derive(Debug, Default)]
pub struct Sent {
    messages: VecDeque<FromViewer>,
    count_of_the_dropped: u64,
    asks_what_was_handled: bool,
}

fn tells_the_state_of_the_viewer(message: &FromViewer) -> bool {
    match message.kind() {
        KindFromViewer::Show
        | KindFromViewer::Looking
        | KindFromViewer::Size
        | KindFromViewer::Taken
        | KindFromViewer::Colours => true,
        KindFromViewer::ChangeTabs
        | KindFromViewer::Start
        | KindFromViewer::Input
        | KindFromViewer::ReadHistory
        | KindFromViewer::OpenQuickTerminal
        | KindFromViewer::Session
        | KindFromViewer::Tell
        | KindFromViewer::SendText
        | KindFromViewer::StartReport => false,
    }
}

#[must_use]
pub fn has_the_request(messages: &[FromViewer], request: RequestNumber) -> bool {
    messages
        .iter()
        .any(|message| message.request() == Some(request))
}

impl Sent {
    pub fn keep(&mut self, message: FromViewer) {
        self.messages.push_back(message);
    }

    pub fn note_the_answer_to(&mut self, request: RequestNumber) {
        let answered = self
            .messages
            .iter()
            .position(|message| message.request() == Some(request));
        if let Some(place) = answered {
            drop(self.messages.drain(..=place));
            self.count_of_the_dropped += u64::try_from(place).unwrap_or(u64::MAX) + 1;
            self.asks_what_was_handled = false;
        }
    }

    #[must_use]
    pub fn waits_for_an_answer(&self) -> bool {
        self.messages
            .iter()
            .any(|message| message.request().is_some())
    }

    pub fn has_to_ask_what_was_handled(&mut self) -> bool {
        let asks =
            !self.asks_what_was_handled && self.messages.len() > MOST_MESSAGES_WITHOUT_AN_ANSWER;
        self.asks_what_was_handled |= asks;
        asks
    }

    #[must_use]
    pub fn left_after(self, handled: u64) -> Vec<FromViewer> {
        let handled = handled.saturating_sub(self.count_of_the_dropped);
        let handled = usize::try_from(handled).unwrap_or(usize::MAX);
        self.messages
            .into_iter()
            .skip(handled)
            .filter(|message| !tells_the_state_of_the_viewer(message))
            .collect()
    }
}
