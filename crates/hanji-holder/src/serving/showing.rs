use std::time::{Duration, Instant};

use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::viewer::{MOST_SHOWN, Show};

use super::engine::Engine;
use super::holder::Holder;
use super::kept_engine::Resized;
use super::limits::a_terminal_takes;
use super::pending::MadeBy;
use super::shown::{Shown, room_of_a_program};
use crate::log::Event;
use crate::programs;
use crate::tabs::ConnectionNumber;

const UNTIL_A_SIZE_IS_TRIED_AGAIN: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TriedSize {
    by: ConnectionNumber,
    room: Room,
    again_at: Option<Instant>,
}

impl<E: Engine> Holder<E> {
    pub(super) fn show(&mut self, message: Show, by: ConnectionNumber) {
        let asker = (by, message.request);
        if let Some(refusal) = self.refusal_of(&message) {
            self.refuse(asker, refusal);
            return;
        }
        let moment = self.next_moment();
        let Some(connection) = self.connections.get_mut(&by) else {
            return;
        };
        let mut before = std::mem::take(&mut connection.shown);
        for asked in message.terminals {
            if connection.shows(asked.terminal) {
                continue;
            }
            let mut shown = before
                .extract_if(.., |shown| shown.terminal == asked.terminal)
                .next()
                .unwrap_or_else(|| Shown::begin(asked.terminal, asked.room, moment));
            shown.is_shown_anew(asked.room, asked.since);
            connection.shown.push(shown);
        }
        let touched = before
            .iter()
            .chain(&connection.shown)
            .map(|shown| shown.terminal)
            .collect::<Vec<_>>();
        for terminal in touched {
            self.decide_the_size_of(terminal);
        }
        self.answer(asker, Outcome::Accepted);
    }

    fn refusal_of(&self, message: &Show) -> Option<Refusal> {
        let asked = &message.terminals;
        if asked.len() > MOST_SHOWN {
            return Some(Refusal::TooManyShown);
        }
        if asked
            .iter()
            .any(|asked| self.tabs.state_of(asked.terminal).is_none())
        {
            return Some(Refusal::TerminalUnknown);
        }
        asked
            .iter()
            .any(|asked| !a_terminal_takes(asked.room.size.columns, asked.room.size.rows))
            .then_some(Refusal::SizeRefused)
    }

    fn keeps_the_size_of_a_handover(&mut self, terminal: TerminalNumber) -> bool {
        if !self.handing_on.sizes_that_stay.contains(&terminal) {
            return false;
        }
        let present = self
            .terminals
            .in_place(terminal)
            .map(|engine| (engine.room.columns, engine.room.rows));
        let moment = self.next_moment();
        let mut shown = self
            .connections
            .values_mut()
            .filter_map(|connection| connection.shown(terminal))
            .collect::<Vec<_>>();
        if shown.iter().all(|shown| shown.claim.typed_at.is_none()) {
            let Some(comes_back) = shown
                .iter_mut()
                .find(|shown| present == Some((shown.room.size.columns, shown.room.size.rows)))
            else {
                return true;
            };
            comes_back.claim.typed_at = Some(moment);
        }
        self.handing_on.sizes_that_stay.remove(&terminal);
        false
    }

    pub(super) fn decide_the_size_of(&mut self, terminal: TerminalNumber) {
        if self.keeps_the_size_of_a_handover(terminal) {
            return;
        }
        let decides = self
            .connections
            .iter()
            .filter_map(|(number, connection)| {
                connection
                    .shown
                    .iter()
                    .find(|shown| shown.terminal == terminal)
                    .map(|shown| (*number, shown.room, shown.claim))
            })
            .reduce(|best, other| {
                if other.2.goes_before(best.2) {
                    other
                } else {
                    best
                }
            });
        let Some((by, room, _)) = decides else {
            self.sizes_tried.remove(&terminal);
            return;
        };
        let was_tried = self
            .sizes_tried
            .get(&terminal)
            .is_some_and(|tried| (tried.by, tried.room) == (by, room));
        if was_tried {
            return;
        }
        let tried = TriedSize {
            by,
            room,
            again_at: None,
        };
        self.sizes_tried.insert(terminal, tried);
        if self.try_the_size_of(terminal) == Some(Resized::Refused) {
            self.size_was_refused(terminal, by);
        }
    }

    fn try_the_size_of(&mut self, terminal: TerminalNumber) -> Option<Resized> {
        let tried = self.sizes_tried.get_mut(&terminal)?;
        let room = room_of_a_program(tried.room);
        let resized = self.terminals.in_place_mut(terminal)?.change_the_room(room);
        tried.again_at =
            (resized == Resized::Refused).then(|| self.now + UNTIL_A_SIZE_IS_TRIED_AGAIN);
        match resized {
            Resized::ItHasThatRoom | Resized::Refused => {}
            Resized::ForThePixelsAlone => self.program_gets_the_room(terminal, room),
            Resized::Changed => {
                self.program_gets_the_room(terminal, room);
                self.terminal_changed(terminal, MadeBy::TheHolder);
            }
            Resized::Failed => self.engine_failed(terminal),
        }
        Some(resized)
    }

    pub(super) fn sizes_are_tried_again_at(&self) -> Option<Instant> {
        self.sizes_tried
            .values()
            .filter_map(|tried| tried.again_at)
            .min()
    }

    pub(super) fn try_the_sizes_again(&mut self) {
        let mut due = Vec::new();
        for (terminal, tried) in &mut self.sizes_tried {
            if tried
                .again_at
                .take_if(|moment| self.now >= *moment)
                .is_some()
            {
                due.push(*terminal);
            }
        }
        for terminal in due {
            self.try_the_size_of(terminal);
        }
    }

    pub(super) fn program_gets_the_room(&mut self, terminal: TerminalNumber, room: programs::Room) {
        if let Err(cause) = self
            .programs
            .resize(programs::TerminalNumber(terminal.0), room)
        {
            self.log.write(Event::RequestFailed {
                result: "program-not-told-its-size",
                error: cause.of_the_system().map(Into::into),
            });
        }
    }

    pub(super) fn terminal_changed(&mut self, terminal: TerminalNumber, made_by: MadeBy) {
        for connection in self
            .connections
            .values_mut()
            .filter(|connection| connection.is_attached())
        {
            connection.pending.terminal(terminal, made_by);
        }
    }
}
