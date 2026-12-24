use hanji_protocol::answer::Refusal;
use hanji_protocol::fault::NotWritten;
use hanji_protocol::holder::FromHolder;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::{History, Screen};
use hanji_protocol::viewer::ReadHistory;

use super::engine::Engine;
use super::holder::Holder;
use super::kept_engine::{NotRead, ReadRows};
use super::rest_of_a_screen::RestOfAScreen;
use crate::tabs::ConnectionNumber;

fn parts_of_a_screen(screen: Screen) -> Result<Vec<Vec<u8>>, NotWritten> {
    screen
        .in_parts()?
        .into_iter()
        .map(|part| FromHolder::Screen(part).to_bytes())
        .collect()
}

fn parts_of_a_history(history: History) -> Result<Vec<Vec<u8>>, NotWritten> {
    history
        .in_parts()?
        .into_iter()
        .map(|part| FromHolder::History(part).to_bytes())
        .collect()
}

fn rest_after(reading: &ReadHistory, read: &ReadRows) -> Option<ReadHistory> {
    let count = u32::try_from(read.count_of_the_rows_that_follow).unwrap_or(u32::MAX);
    let count_of_the_read_rows = u64::try_from(read.rows.len()).unwrap_or(u64::MAX);
    (count > 0).then(|| ReadHistory {
        first_row: read
            .number_of_the_first_row
            .saturating_add(count_of_the_read_rows),
        count,
        ..*reading
    })
}

impl<E: Engine> Holder<E> {
    pub(super) fn read_the_screen_for(&mut self, to: ConnectionNumber, terminal: TerminalNumber) {
        let moment = self.next_moment();
        let Some(shown) = self
            .connections
            .get_mut(&to)
            .and_then(|connection| connection.shown(terminal))
        else {
            return;
        };
        let Some(engine) = self.terminals.in_place_mut(terminal) else {
            return;
        };
        let mark = engine.mark();
        match engine.screen(terminal, shown.since) {
            Ok(read) => {
                shown.is_drawn(read.0.sequence, (mark, moment));
                self.send_the_screen(to, read);
            }
            Err(cause) => self.the_screen_was_not_read(terminal, &cause),
        }
    }

    pub(super) fn read_the_rest_of_the_screen_for(
        &mut self,
        to: ConnectionNumber,
        rest: RestOfAScreen,
    ) {
        let terminal = rest.heading.terminal;
        let read = self
            .terminals
            .in_place_mut(terminal)
            .map_or(Ok(None), |engine| engine.rest_of_a_screen(&rest));
        match read {
            Ok(Some(read)) => {
                self.send_the_screen(to, read);
                return;
            }
            Ok(None) => {}
            Err(cause) => self.the_screen_was_not_read(terminal, &cause),
        }
        self.send_the_screen(to, (rest.heading, None));
        if let Some(shown) = self
            .connections
            .get_mut(&to)
            .and_then(|connection| connection.shown(terminal))
        {
            shown.is_to_be_drawn_whole();
        }
    }

    fn send_the_screen(&mut self, to: ConnectionNumber, read: (Screen, Option<RestOfAScreen>)) {
        let (screen, rest) = read;
        match (parts_of_a_screen(screen), self.connections.get_mut(&to)) {
            (Ok(parts), Some(connection)) => connection.pending.screen(parts, rest),
            (Err(cause), _) => self.message_was_not_written(&cause),
            (Ok(_), None) => {}
        }
    }

    fn the_screen_was_not_read(&mut self, terminal: TerminalNumber, cause: &NotRead) {
        match cause {
            NotRead::NoMemory | NotRead::HistoryChanged(_) => {
                self.the_reading_got_no_memory();
            }
            NotRead::NotWritten(cause) => self.message_was_not_written(cause),
            NotRead::Failed => self.engine_failed(terminal),
        }
        let now = self.now;
        if let Some(engine) = self.terminals.in_place_mut(terminal) {
            engine.rests_for_want_of_memory(now);
        }
    }

    fn send_the_history(&mut self, to: ConnectionNumber, read: (History, Option<ReadHistory>)) {
        let (history, rest) = read;
        match (parts_of_a_history(history), self.connections.get_mut(&to)) {
            (Ok(parts), Some(connection)) => connection.pending.history(parts, rest),
            (Err(cause), _) => self.message_was_not_written(&cause),
            (Ok(_), None) => {}
        }
    }

    pub(super) fn read_the_history_for(&mut self, to: ConnectionNumber, reading: &ReadHistory) {
        let asker = (to, reading.request);
        let rows = reading.first_row..reading.first_row.saturating_add(u64::from(reading.count));
        if self.tabs.state_of(reading.terminal).is_none() {
            self.refuse(asker, Refusal::TerminalUnknown);
            return;
        }
        let Some(engine) = self.terminals.in_place_mut(reading.terminal) else {
            let nothing = History {
                request: reading.request,
                numbering: reading.numbering,
                number_of_the_oldest_row: 0,
                number_of_the_first_row: 0,
                rows: Vec::new(),
                more_follows: false,
            };
            self.send_the_history(to, (nothing, None));
            return;
        };
        match engine.history(reading.numbering, &rows) {
            Ok(read) => {
                let rest = rest_after(reading, &read);
                let history = History {
                    request: reading.request,
                    numbering: read.numbering,
                    number_of_the_oldest_row: read.number_of_the_oldest_row,
                    number_of_the_first_row: read.number_of_the_first_row,
                    rows: read.rows,
                    more_follows: rest.is_some(),
                };
                self.send_the_history(to, (history, rest));
            }
            Err(NotRead::HistoryChanged(present)) => {
                self.refuse(asker, Refusal::HistoryChanged(present));
            }
            Err(NotRead::NoMemory) => {
                let refusal = self.the_reading_got_no_memory();
                self.refuse(asker, refusal);
            }
            Err(NotRead::NotWritten(cause)) => {
                self.message_was_not_written(&cause);
                self.refuse(asker, Refusal::NoMemory);
            }
            Err(NotRead::Failed) => {
                self.engine_failed(reading.terminal);
                self.refuse(asker, Refusal::NoMemory);
            }
        }
    }
}
