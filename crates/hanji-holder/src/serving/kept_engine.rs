use std::mem;
use std::ops::Range;
use std::panic::{self, AssertUnwindSafe};
use std::time::{Duration, Instant};

use hanji_engine::terminal::{self as engine, Failure, Terminal, ViewerColors};
use hanji_protocol::fault::NotWritten;
use hanji_protocol::numbers::{Numbering, SequenceNumber, Size, TerminalNumber};
use hanji_protocol::parts::those_that_fit;
use hanji_protocol::row::Row;
use hanji_protocol::screen::{ChangedRow, Screen};
use hanji_protocol::terminal::StatusRecord;

use super::engine::Engine;
use super::limits::MOST_BYTES_MADE_AT_ONCE;
use super::rest_of_a_screen::{RestOfAScreen, begun, rows_as_they_are_now};
use super::translating::{cursor_of, modes_of, record_of, row_of, screen_in_use, size_of};
use crate::programs::Room;
use crate::tabs::StartFailure;

const LONGEST_HOLD_OF_A_PICTURE: Duration = Duration::from_secs(1);
const UNTIL_THE_NEXT_READING_WITHOUT_MEMORY: Duration = Duration::from_secs(1);
const BETWEEN_TWO_FAULTS_THAT_ARE_APART: Duration = Duration::from_secs(10);
const FLAG_OF_EACH_KEY_AS_A_SEQUENCE: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fault;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotRead {
    NoMemory,
    HistoryChanged(Numbering),
    NotWritten(NotWritten),
    Failed,
}

impl From<NotWritten> for NotRead {
    fn from(cause: NotWritten) -> Self {
        Self::NotWritten(cause)
    }
}

impl From<Failure> for NotRead {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::HistoryChanged(present) => Self::HistoryChanged(Numbering(present.0)),
            Failure::SizeRefused | Failure::StateNotRead | Failure::NoMemory(_) => Self::NoMemory,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resized {
    ItHasThatRoom,
    ForThePixelsAlone,
    Changed,
    Refused,
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Mark {
    pub engine: u64,
    pub(super) count: u64,
}

#[derive(Debug, Default)]
pub struct Changed {
    pub title: bool,
    pub records: bool,
}

#[derive(Debug, Default)]
pub struct Told {
    pub replies: Vec<u8>,
    pub rang: bool,
    pub asked_to_copy: bool,
    pub changed: Changed,
}

#[derive(Debug)]
pub struct ReadRows {
    pub numbering: Numbering,
    pub number_of_the_oldest_row: u64,
    pub number_of_the_first_row: u64,
    pub rows: Vec<Row>,
    pub count_of_the_rows_that_follow: usize,
}

#[derive(Debug)]
struct Heard {
    replies: Vec<u8>,
    rang: bool,
    copied: Option<String>,
    title: String,
    records: Vec<StatusRecord>,
    held: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub number: u64,
    pub until: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AskedForms {
    pub paste_is_marked: bool,
    pub each_key_is_a_sequence: bool,
}

#[derive(Debug)]
pub struct KeptEngine<E> {
    pub(super) engine: Option<E>,
    pub(super) mark: Mark,
    pub(super) room: Room,
    pub(super) held: Option<Held>,
    pub(super) lacks_memory_until: Option<Instant>,
    pub(super) failed_at: Option<Instant>,
    pub(super) title: String,
    pub(super) records: Vec<StatusRecord>,
    pub(super) copied: Option<String>,
}

pub fn at_the_border<Outcome>(work: impl FnOnce() -> Outcome) -> Result<Outcome, Fault> {
    panic::catch_unwind(AssertUnwindSafe(work)).or(Err(Fault))
}

fn made<E: Engine>(room: Room, colors: ViewerColors) -> Result<E, StartFailure> {
    let size = engine::Size {
        columns: room.columns,
        rows: room.rows,
    };
    let made = at_the_border(|| {
        E::of_size(size).map(|mut engine| {
            engine.terminal_mut().set_the_colors_of_the_viewer(colors);
            engine
        })
    });
    match made {
        Ok(Ok(engine)) => Ok(engine),
        Ok(Err(Failure::SizeRefused)) => Err(StartFailure::SizeRefused),
        Ok(Err(Failure::NoMemory(_) | Failure::HistoryChanged(_) | Failure::StateNotRead))
        | Err(Fault) => Err(StartFailure::NoMemory),
    }
}

fn heard_from(terminal: &mut Terminal) -> Heard {
    Heard {
        replies: terminal.take_the_replies(),
        rang: terminal.take_the_bell(),
        copied: terminal.take_the_copied_text(),
        title: terminal.title().to_owned(),
        records: terminal.status_records().iter().map(record_of).collect(),
        held: terminal.number_of_the_held_picture(),
    }
}

impl<E: Engine> KeptEngine<E> {
    pub fn begin(number: u64, room: Room, colors: ViewerColors) -> Result<Self, StartFailure> {
        Ok(Self {
            engine: Some(made(room, colors)?),
            mark: Mark {
                engine: number,
                count: 0,
            },
            room,
            held: None,
            lacks_memory_until: None,
            failed_at: None,
            title: String::new(),
            records: Vec::new(),
            copied: None,
        })
    }

    pub fn begin_anew(&mut self, number: u64, colors: ViewerColors) {
        *self = Self {
            engine: made(self.room, colors).ok(),
            mark: Mark {
                engine: number,
                count: 0,
            },
            room: self.room,
            held: None,
            lacks_memory_until: None,
            failed_at: self.failed_at,
            title: String::new(),
            records: Vec::new(),
            copied: None,
        };
    }

    pub fn is_there(&self) -> bool {
        self.engine.is_some()
    }

    pub fn mark(&self) -> Mark {
        self.mark
    }

    pub fn size(&self) -> Option<Size> {
        self.engine
            .as_ref()
            .map(|engine| size_of(engine.terminal().size()))
    }

    pub fn asked_forms(&self) -> AskedForms {
        self.engine
            .as_ref()
            .map(Engine::terminal)
            .map_or_default(|terminal| AskedForms {
                paste_is_marked: terminal.input_modes().paste_is_marked,
                each_key_is_a_sequence: terminal.keyboard_flags() & FLAG_OF_EACH_KEY_AS_A_SEQUENCE
                    != 0,
            })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn records(&self) -> &[StatusRecord] {
        &self.records
    }

    pub fn copied(&self) -> Option<&str> {
        self.copied.as_deref()
    }

    pub fn wakes_at(&self) -> Option<Instant> {
        self.held
            .map(|held| held.until)
            .into_iter()
            .chain(self.lacks_memory_until)
            .min()
    }

    pub fn is_drawn_by(&self, sent: Option<SequenceNumber>) -> bool {
        self.held.is_some_and(|held| {
            sent == Some(SequenceNumber {
                engine: self.mark.engine,
                change: held.number,
            })
        })
    }

    pub fn can_be_read(&self) -> bool {
        self.engine.is_some() && self.lacks_memory_until.is_none()
    }

    pub fn failed(&mut self, now: Instant) -> bool {
        let is_the_first = self.failed_at.is_none_or(|before| {
            now.saturating_duration_since(before) > BETWEEN_TWO_FAULTS_THAT_ARE_APART
        });
        self.failed_at = Some(now);
        is_the_first
    }

    pub fn room_that_makes_the_program_draw(&mut self) -> Room {
        self.room.cell_width ^= 1;
        self.room
    }

    fn note_a_change(&mut self) {
        self.mark.count += 1;
    }

    fn work_on<Outcome>(&mut self, work: impl FnOnce(&mut E) -> Outcome) -> Result<Outcome, Fault> {
        let engine = self.engine.as_mut().ok_or(Fault)?;
        let done = at_the_border(|| work(engine));
        if done.is_err() {
            self.engine = None;
        }
        done
    }

    fn told(&mut self, heard: Heard, now: Instant) -> Told {
        self.note_a_change();
        self.held = heard.held.map(|number| {
            self.held
                .filter(|held| held.number == number)
                .unwrap_or_else(|| Held {
                    number,
                    until: now + LONGEST_HOLD_OF_A_PICTURE,
                })
        });
        let asked_to_copy = heard.copied.is_some();
        self.copied = heard.copied.or_else(|| self.copied.take());
        Told {
            replies: heard.replies,
            rang: heard.rang,
            asked_to_copy,
            changed: Changed {
                title: mem::replace(&mut self.title, heard.title) != self.title,
                records: mem::replace(&mut self.records, heard.records) != self.records,
            },
        }
    }

    pub fn take(&mut self, output: &[u8], now: Instant) -> Result<Told, Fault> {
        let heard = self.work_on(|engine| {
            engine.take(output);
            heard_from(engine.terminal_mut())
        })?;
        Ok(self.told(heard, now))
    }

    pub fn its_program_ended(&mut self, now: Instant) -> Result<Told, Fault> {
        let heard = self.work_on(|engine| {
            engine.terminal_mut().the_program_ended();
            heard_from(engine.terminal_mut())
        })?;
        Ok(self.told(heard, now))
    }

    pub fn set_the_colors(&mut self, colors: ViewerColors) -> Result<(), Fault> {
        if self.engine.is_none() {
            return Ok(());
        }
        self.work_on(|engine| engine.terminal_mut().set_the_colors_of_the_viewer(colors))
    }

    pub fn time_passed(&mut self, now: Instant) -> Result<(), Fault> {
        self.lacks_memory_until.take_if(|until| now >= *until);
        if self.held.is_none_or(|held| now < held.until) {
            return Ok(());
        }
        self.held = None;
        self.note_a_change();
        self.work_on(|engine| engine.terminal_mut().end_the_picture())
    }

    pub fn change_the_room(&mut self, room: Room) -> Resized {
        if room == self.room {
            return Resized::ItHasThatRoom;
        }
        if (room.columns, room.rows) == (self.room.columns, self.room.rows) {
            self.room = room;
            return Resized::ForThePixelsAlone;
        }
        let size = engine::Size {
            columns: room.columns,
            rows: room.rows,
        };
        match self.work_on(|engine| engine.change_the_size(size)) {
            Ok(Ok(())) => {
                self.room = room;
                self.note_a_change();
                Resized::Changed
            }
            Ok(Err(
                Failure::SizeRefused
                | Failure::NoMemory(_)
                | Failure::HistoryChanged(_)
                | Failure::StateNotRead,
            )) => Resized::Refused,
            Err(Fault) => Resized::Failed,
        }
    }

    pub fn screen(
        &mut self,
        terminal: TerminalNumber,
        since: Option<SequenceNumber>,
    ) -> Result<(Screen, Option<RestOfAScreen>), NotRead> {
        let number = self.mark.engine;
        let since = since
            .filter(|since| since.engine == number)
            .map(|since| since.change);
        self.work_on(|engine| {
            let read = engine.read_the_screen(since)?;
            let heading = Screen {
                terminal,
                sequence: SequenceNumber {
                    engine: number,
                    change: read.number,
                },
                size: size_of(read.size),
                in_use: screen_in_use(&read),
                numbering: Numbering(read.numbering.0),
                cursor: cursor_of(&read),
                modes: modes_of(&read),
                rows: Vec::new(),
                more_follows: false,
            };
            let owed = RestOfAScreen {
                heading,
                places: read.rows.iter().map(|changed| changed.place).collect(),
            };
            let rows = read.rows.iter().map(|changed| ChangedRow {
                place: changed.place,
                row: row_of(engine.terminal(), &changed.row),
            });
            Ok(begun(owed, rows)?)
        })
        .unwrap_or(Err(NotRead::Failed))
    }

    pub fn rest_of_a_screen(
        &mut self,
        rest: &RestOfAScreen,
    ) -> Result<Option<(Screen, Option<RestOfAScreen>)>, NotRead> {
        if rest.heading.sequence.engine != self.mark.engine || !self.can_be_read() {
            return Ok(None);
        }
        self.work_on(|engine| {
            let Some(rows) = rows_as_they_are_now(engine, rest)? else {
                return Ok(None);
            };
            let rows = rows.iter().map(|(place, row)| ChangedRow {
                place: *place,
                row: row_of(engine.terminal(), row),
            });
            Ok(Some(begun(rest.clone(), rows)?))
        })
        .unwrap_or(Err(NotRead::Failed))
    }

    #[cfg(unix)]
    pub fn written_state(&mut self) -> Result<Vec<u8>, NotRead> {
        if self.engine.is_none() {
            return Ok(Vec::new());
        }
        self.work_on(|engine| engine.write_the_state().map_err(NotRead::from))
            .unwrap_or(Err(NotRead::Failed))
    }

    pub fn rests_for_want_of_memory(&mut self, now: Instant) {
        self.lacks_memory_until = Some(now + UNTIL_THE_NEXT_READING_WITHOUT_MEMORY);
    }

    pub fn history(
        &mut self,
        numbering: Numbering,
        rows: &Range<u64>,
    ) -> Result<ReadRows, NotRead> {
        self.work_on(|engine| {
            let read = engine.read_the_history(engine::Numbering(numbering.0), rows)?;
            let rows = read.rows.iter().map(|row| row_of(engine.terminal(), row));
            let rows = those_that_fit(rows, MOST_BYTES_MADE_AT_ONCE)?;
            Ok(ReadRows {
                numbering: Numbering(read.numbering.0),
                number_of_the_oldest_row: read.number_of_the_oldest_row,
                number_of_the_first_row: read.number_of_the_first_row,
                count_of_the_rows_that_follow: read.rows.len() - rows.len(),
                rows,
            })
        })
        .unwrap_or(Err(NotRead::Failed))
    }
}
