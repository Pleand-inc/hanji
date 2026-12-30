use hanji_protocol::answer::{Records, Refusal};
use hanji_protocol::fault::NotWritten;
use hanji_protocol::holder::{Clipboard, FromHolder};
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::terminal::{State, Terminal, TerminalInADistribution};

use super::connection::Connection;
use super::engine::Engine;
use super::holder::Holder;
use super::pending::Next;
use crate::log::Event;
use crate::programs;
use crate::tabs::ConnectionNumber;

impl<E: Engine> Holder<E> {
    pub(super) fn send_to_the_connections(&mut self) {
        let mut others_may_have_more = true;
        while others_may_have_more {
            others_may_have_more = false;
            for number in self.connections.keys().copied().collect::<Vec<_>>() {
                others_may_have_more |= self.sends_or_ends(number);
            }
        }
    }

    fn sends_or_ends(&mut self, number: ConnectionNumber) -> bool {
        let mut has_sent = false;
        while let Some(connection) = self.connections.get_mut(&number) {
            if !connection.line.send(self.now) {
                break;
            }
            let Some(message) = self.next_message_for(number) else {
                break;
            };
            if let Some(connection) = self.connections.get_mut(&number) {
                connection.line.put(message);
                has_sent = true;
            }
        }
        let is_over = self
            .connections
            .get(&number)
            .is_some_and(|connection| connection.line.is_over());
        if is_over {
            self.connection_ended(number);
        }
        has_sent || is_over
    }

    pub fn next_message_for(&mut self, number: ConnectionNumber) -> Option<Vec<u8>> {
        loop {
            let due = self.screen_that_is_due_for(number);
            let next = self.connections.get_mut(&number)?.pending.next(due)?;
            if let Some(message) = self.message_of(next, number) {
                return Some(message);
            }
        }
    }

    fn screen_that_is_due_for(&self, number: ConnectionNumber) -> Option<TerminalNumber> {
        self.connections
            .get(&number)?
            .shown
            .iter()
            .filter(|shown| {
                self.terminals
                    .in_place(shown.terminal)
                    .is_some_and(|engine| {
                        engine.can_be_read()
                            && shown.wants(engine.mark())
                            && (shown.was_never_drawn() || !engine.is_drawn_by(shown.since))
                    })
            })
            .min_by_key(|shown| shown.drawn_at())
            .map(|shown| shown.terminal)
    }

    fn message_of(&mut self, next: Next, to: ConnectionNumber) -> Option<Vec<u8>> {
        let message = match next {
            Next::List => FromHolder::Tabs(self.tabs.list()),
            Next::Start(terminal) => {
                FromHolder::Terminal(self.terminal_in_the_state((terminal, State::Starting)))
            }
            Next::Terminal(terminal) => {
                self.told_with_its_distribution(self.terminal_as_it_is(terminal)?, to)
            }
            Next::Bell(terminal) => FromHolder::Bell(terminal),
            Next::CopiedText(terminal) => FromHolder::Clipboard(Clipboard {
                terminal,
                text: self.terminals.in_place(terminal)?.copied()?.to_owned(),
            }),
            Next::StandingOfTheRecords => FromHolder::Records(self.standing_of_the_records()),
            Next::RecordsSetAside => FromHolder::Records(Records::SetAside {
                file: self.keeping.set_aside()?.to_owned(),
            }),
            Next::Refusal(refusal) => refusal,
            Next::Answer(answer) => {
                self.a_request_was_answered(to);
                FromHolder::Answer(answer)
            }
            Next::PartOfTheHistory(part) => {
                self.a_part_of_the_history_goes(to);
                return Some(part);
            }
            Next::History(reading) => {
                self.read_the_history_for(to, &reading);
                let pending = &mut self.connections.get_mut(&to)?.pending;
                let first = pending.next_part_of_the_history()?;
                self.a_part_of_the_history_goes(to);
                return Some(first);
            }
            Next::PartOfTheScreen(part) => return Some(part),
            Next::RestOfTheScreen(rest) => {
                self.read_the_rest_of_the_screen_for(to, rest);
                return self.first_part_of_the_screen_for(to);
            }
            Next::Screen(terminal) => {
                self.read_the_screen_for(to, terminal);
                return self.first_part_of_the_screen_for(to);
            }
        };
        message
            .to_bytes()
            .inspect_err(|cause| self.message_was_not_written(cause))
            .ok()
    }

    fn first_part_of_the_screen_for(&mut self, to: ConnectionNumber) -> Option<Vec<u8>> {
        self.connections
            .get_mut(&to)?
            .pending
            .next_part_of_the_screen()
    }

    fn a_part_of_the_history_goes(&mut self, to: ConnectionNumber) {
        let goes_on = self
            .connections
            .get(&to)
            .is_some_and(|connection| connection.pending.history_goes_on());
        if !goes_on {
            self.a_request_was_answered(to);
        }
    }

    fn a_request_was_answered(&mut self, to: ConnectionNumber) {
        if let Some(connection) = self.connections.get_mut(&to) {
            connection.unanswered_requests = connection.unanswered_requests.saturating_sub(1);
        }
    }

    pub(super) fn message_was_not_written(&mut self, cause: &NotWritten) {
        self.log.write(Event::RequestFailed {
            result: match cause {
                NotWritten::TooLong(_) | NotWritten::VersionTooLong(_) => "message-too-long",
                NotWritten::Body(_) => "message-not-written",
            },
            error: None,
        });
    }

    fn terminal_as_it_is(&self, number: TerminalNumber) -> Option<Terminal> {
        let state = self.tabs.state_of(number)?;
        Some(self.terminal_in_the_state((number, state)))
    }

    fn told_with_its_distribution(&self, terminal: Terminal, to: ConnectionNumber) -> FromHolder {
        let is_told_the_name = terminal.state == State::Running
            && self
                .connections
                .get(&to)
                .is_some_and(Connection::is_told_of_distributions);
        let distribution = self
            .programs
            .distribution_of(programs::TerminalNumber(terminal.number.0))
            .filter(|_| is_told_the_name)
            .map(str::to_owned);
        match distribution {
            Some(distribution) => FromHolder::TerminalInADistribution(TerminalInADistribution {
                terminal,
                distribution,
            }),
            None => FromHolder::Terminal(terminal),
        }
    }

    fn terminal_in_the_state(&self, (number, state): (TerminalNumber, State)) -> Terminal {
        let engine = self.terminals.in_place(number);
        Terminal {
            number,
            state,
            size: engine.and_then(super::kept_engine::KeptEngine::size),
            title: engine
                .map(super::kept_engine::KeptEngine::title)
                .filter(|title| !title.is_empty())
                .map(str::to_owned),
            records: engine.map_or_default(|engine| engine.records().to_vec()),
        }
    }

    pub(super) fn the_reading_got_no_memory(&mut self) -> Refusal {
        self.log.write(Event::RequestFailed {
            result: "no-memory",
            error: None,
        });
        Refusal::NoMemory
    }
}
