mod answering;
mod arranging;
mod changing;
mod counting;
mod ending;
mod history;
mod holding;
mod input;
mod joining;
mod linking;
mod making_room;
mod marks;
mod moving;
mod reading;
mod runs;
mod sequences;
mod sizing;
mod state;
mod strings;
mod switching;
mod telling;
mod writing;

use std::collections::TryReserveError;
use std::fmt;

pub use crate::cell::{Cell, Kind, ReadCell};
use crate::character_sets::CharacterSets;
use crate::cursor::{Cursor, SavedCursor};
pub use crate::cursor_look::{CursorLook, CursorShape};
pub use crate::directory::Directory;
use crate::grid::Grid;
use crate::history::History;
pub use crate::input_modes::{InputModes, KeyForm, ModifyOtherKeys, MouseForm, MouseReports};
use crate::keyboard_stack::KeyboardStack;
pub use crate::link_table::LinkNumber;
use crate::link_table::LinkTable;
pub use crate::look::{Attribute, Color, Look, Underline};
pub use crate::look_table::LookNumber;
use crate::look_table::LookTable;
use crate::pen::Pen;
pub use crate::place::{Place, Span};
pub use crate::points::Points;
use crate::reader::{
    Event, Reader, characters_beyond_ascii_at_the_start_of, letters_at_the_start_of,
};
pub use crate::reads::{Numbering, ReadHistory, ReadRow, ReadScreen};
use crate::replies::{EndOfAnOsc, Replies};
pub use crate::row::Row;
pub use crate::size::Size;
pub use crate::status_reading::{BlockedOn, Status};
pub use crate::statuses::StatusRecord;
use crate::statuses::StatusRecords;
use crate::tab_stops::TabStops;
pub use crate::viewer_colors::{Rgb, ViewerColors};
use ending::{EntryOfTheAlternateScreen, StartOfACommand};
use holding::Picture;
use joining::Joining;
use sequences::{BACKSPACE, CARRIAGE_RETURN};
pub use strings::MOST_BYTES_OF_A_COPIED_TEXT;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Failure {
    SizeRefused,
    HistoryChanged(Numbering),
    StateNotRead,
    NoMemory(TryReserveError),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeRefused => formatter.write_str("size-refused"),
            Self::HistoryChanged(Numbering(present)) => {
                write!(formatter, "history-changed: the numbering is {present}")
            }
            Self::StateNotRead => formatter.write_str("state-not-read"),
            Self::NoMemory(cause) => write!(formatter, "no-memory: {cause}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScreenInUse {
    #[default]
    Main,
    Alternate,
}

#[derive(Debug)]
struct Screen {
    grid: Grid,
    saved_cursor: Option<SavedCursor>,
    keyboard: KeyboardStack,
}

impl Screen {
    fn new(size: Size) -> Result<Self, TryReserveError> {
        Ok(Self {
            grid: Grid::new(size)?,
            saved_cursor: None,
            keyboard: KeyboardStack::default(),
        })
    }
}

#[derive(Debug)]
struct Modes {
    wraps: bool,
    inserts: bool,
    places_count_from_the_margins: bool,
}

impl Default for Modes {
    fn default() -> Self {
        Self {
            wraps: true,
            inserts: false,
            places_count_from_the_margins: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct LastCharacter {
    points: Points,
    cells: u8,
    lacks_points: bool,
}

#[derive(Debug)]
pub struct Terminal {
    size: Size,
    reader: Reader,
    main: Screen,
    alternate: Screen,
    in_use: ScreenInUse,
    cursor: Cursor,
    cursor_left_on_the_main_screen: Cursor,
    pen: Pen,
    sets: CharacterSets,
    modes: Modes,
    margins: Span,
    tab_stops: TabStops,
    last_character: Option<LastCharacter>,
    joining: Joining,
    looks: LookTable,
    history: History,
    links: LinkTable,
    open_link: Option<LinkNumber>,
    input_modes: InputModes,
    cursor_look: CursorLook,
    number_of_the_last_change: u64,
    held_picture: Option<Picture>,
    entry_of_the_alternate_screen: EntryOfTheAlternateScreen,
    start_of_the_command: Option<StartOfACommand>,
    viewer_colors: ViewerColors,
    replies: Replies,
    title: String,
    directory: Option<Directory>,
    copied_text: Option<String>,
    bell_rang: bool,
    statuses: StatusRecords,
    lacked_memory: bool,
}

impl Terminal {
    pub fn new(size: Size) -> Result<Self, Failure> {
        if !size.is_within_the_limits() {
            return Err(Failure::SizeRefused);
        }
        Ok(Self {
            size,
            reader: Reader::default(),
            main: Screen::new(size).map_err(Failure::NoMemory)?,
            alternate: Screen::new(size).map_err(Failure::NoMemory)?,
            in_use: ScreenInUse::default(),
            cursor: Cursor::default(),
            cursor_left_on_the_main_screen: Cursor::default(),
            pen: Pen::default(),
            sets: CharacterSets::default(),
            modes: Modes::default(),
            margins: every_row_of(size),
            tab_stops: TabStops::default(),
            last_character: None,
            joining: Joining::default(),
            looks: LookTable::default(),
            history: History::new(size.columns),
            links: LinkTable::default(),
            open_link: None,
            input_modes: InputModes::default(),
            cursor_look: CursorLook::default(),
            number_of_the_last_change: 0,
            held_picture: None,
            entry_of_the_alternate_screen: EntryOfTheAlternateScreen::default(),
            start_of_the_command: None,
            viewer_colors: ViewerColors::default(),
            replies: Replies::default(),
            title: String::new(),
            directory: None,
            copied_text: None,
            bell_rang: false,
            statuses: StatusRecords::default(),
            lacked_memory: false,
        })
    }

    pub fn take(&mut self, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.begin_another_number();
        let mut left = bytes;
        while let Some((byte, behind)) = left.split_first() {
            let count = self.take_several_at_once(left);
            left = if count == 0 {
                self.take_a_byte(*byte);
                behind
            } else {
                left.get(count..).unwrap_or_default()
            };
        }
        self.let_a_lost_picture_go();
    }

    fn take_several_at_once(&mut self, bytes: &[u8]) -> usize {
        if !self.reader.is_between_characters() {
            return self.reader.keep_the_letters_of_a_string(bytes);
        }
        let letters = letters_at_the_start_of(bytes);
        if !letters.is_empty() {
            self.reader.pass_over(letters.len());
            self.print_letters(letters);
            return letters.len();
        }
        if let Some(whole) = self.reader.read_a_whole_control_sequence(bytes) {
            if let Event::ControlSequence(last) = whole.event {
                self.obey_a_control_sequence(last);
            }
            return whole.bytes;
        }
        if let Some(control @ BACKSPACE..=CARRIAGE_RETURN) = bytes.first() {
            self.reader.pass_over(1);
            self.obey_a_control(*control);
            return 1;
        }
        let characters = characters_beyond_ascii_at_the_start_of(bytes);
        self.reader.pass_over(characters.len());
        self.print_characters(characters);
        characters.len()
    }

    fn take_a_byte(&mut self, byte: u8) {
        if self.reader.needs_room_for(byte) {
            self.with_room(|terminal| Ok(terminal.reader.make_room()?));
        }
        let step = self.reader.step(byte);
        if step.mark_first {
            self.print(char::REPLACEMENT_CHARACTER);
        }
        self.carry_out(&step.event, byte);
    }

    fn carry_out(&mut self, event: &Event, last_byte: u8) {
        match event {
            Event::Nothing => {}
            Event::Osc(string) => self.obey_an_osc(string, EndOfAnOsc::made_by(last_byte)),
            Event::Dcs(string) => self.obey_a_dcs(string),
            Event::Character(character) => self.print(*character),
            Event::Control(byte) => self.obey_a_control(*byte),
            Event::Escape(last) => self.obey_an_escape(*last),
            Event::ControlSequence(last) => self.obey_a_control_sequence(*last),
            Event::LackedMemory => self.lacked_memory = true,
        }
    }

    fn screen(&self) -> &Screen {
        self.screen_named(self.in_use)
    }

    fn screen_mut(&mut self) -> &mut Screen {
        self.screen_named_mut(self.in_use)
    }

    fn screen_named(&self, screen: ScreenInUse) -> &Screen {
        match screen {
            ScreenInUse::Main => &self.main,
            ScreenInUse::Alternate => &self.alternate,
        }
    }

    fn screen_named_mut(&mut self, screen: ScreenInUse) -> &mut Screen {
        match screen {
            ScreenInUse::Main => &mut self.main,
            ScreenInUse::Alternate => &mut self.alternate,
        }
    }
}

fn every_row_of(size: Size) -> Span {
    Span {
        first: 0,
        end: size.rows,
    }
}
