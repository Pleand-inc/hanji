use std::mem;
use std::time::{Duration, Instant};

use hanji_protocol::closing::{Closing, Reason};
use hanji_protocol::holder::FromHolder;

use super::connection::Connection;
use super::engine::Engine;
use super::holder::Holder;
use super::line::Line;
use crate::log::Event;
use crate::tabs::ConnectionNumber;

const LONGEST_FAREWELL: Duration = Duration::from_secs(1);
const MOST_THAT_LEAVE: usize = 64;

#[derive(Debug)]
pub struct LeavingLine {
    pub line: Line,
    pub until: Instant,
}

fn limit_that_was_reached(reason: &Reason) -> Option<&'static str> {
    match reason {
        Reason::ViewerSilent => Some("viewer-silent"),
        Reason::TooManyViewers => Some("too-many-viewers"),
        Reason::TooManyRequests => Some("too-many-requests"),
        Reason::MessageSize => Some("message-size"),
        Reason::VersionNotCommon(_)
        | Reason::MessageMalformed
        | Reason::OnlyOnThisComputer
        | Reason::HandedOver
        | Reason::NewVersionMissing
        | Reason::StateNotRead
        | Reason::TrialFailed
        | Reason::StateNotWritten
        | Reason::HandoverTimedOut
        | Reason::Busy
        | Reason::NoMemory
        | Reason::OfALaterVersion(_) => None,
    }
}

impl<E: Engine> Holder<E> {
    pub(super) fn close(&mut self, number: ConnectionNumber, reason: Reason) {
        let Some(mut connection) = self.connections.remove(&number) else {
            return;
        };
        if let Some(limit) = limit_that_was_reached(&reason) {
            self.log.write(Event::LimitReached { limit });
        }
        let closing = FromHolder::Closing(Closing {
            reason,
            handled_messages: connection.handled_messages,
        });
        self.it_is_gone(number, &connection);
        if let Ok(bytes) = closing.to_bytes() {
            connection.line.put(bytes);
        }
        if !connection.line.send(self.now)
            && !connection.line.is_over()
            && self.leaving.len() < MOST_THAT_LEAVE
        {
            self.leaving.push(LeavingLine {
                line: connection.line,
                until: self.now + LONGEST_FAREWELL,
            });
        }
    }

    pub fn connection_ended(&mut self, number: ConnectionNumber) {
        if let Some(connection) = self.connections.remove(&number) {
            self.it_is_gone(number, &connection);
        }
    }

    fn it_is_gone(&mut self, number: ConnectionNumber, connection: &Connection) {
        if !connection.is_attached() {
            return;
        }
        self.log.write(Event::ViewerLeft { viewer: number.0 });
        let reaction = self.tabs.viewer_left(number, self.now);
        self.react(reaction);
        for shown in &connection.shown {
            self.decide_the_size_of(shown.terminal);
        }
        self.another_device_may_be_attached();
    }

    pub(super) fn close_those_whose_time_is_over(&mut self) {
        let now = self.now;
        let is_over = |moment: Option<Instant>| moment.is_some_and(|moment| now >= moment);
        let numbers = self
            .connections
            .iter()
            .filter(|(_, connection)| is_over(connection.wakes_at()))
            .map(|(number, connection)| (*number, is_over(connection.line.is_given_up_at())))
            .collect::<Vec<_>>();
        for (number, takes_nothing) in numbers {
            if takes_nothing {
                self.close(number, Reason::ViewerSilent);
            } else {
                self.connection_ended(number);
            }
        }
    }

    pub(super) fn send_to_those_that_leave(&mut self) {
        let now = self.now;
        self.leaving.retain_mut(|leaving| {
            !leaving.line.send(now) && !leaving.line.is_over() && now < leaving.until
        });
    }

    pub(super) fn takes_leave_of_all(&mut self) -> Vec<LeavingLine> {
        let until = (self.clock)() + LONGEST_FAREWELL;
        mem::take(&mut self.connections)
            .into_values()
            .map(|connection| connection.line)
            .chain(self.leaving.drain(..).map(|leaving| leaving.line))
            .map(|line| LeavingLine { line, until })
            .collect()
    }
}
