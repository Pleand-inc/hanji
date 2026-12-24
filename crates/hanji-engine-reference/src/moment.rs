use std::ops::RangeInclusive;

use hanji_engine::reader::Sequence;
use hanji_engine::terminal::{
    InputModes, Kind, Place, ReadCell, Row, ScreenInUse, Size, Span, Terminal,
};
use hanji_engine::unicode::cells_alone;

use crate::allowed::{
    CursorsBehindTheText, RowBeforeAWideCharacter, SavedOnTheAlternateScreen, SavedOnTheMainScreen,
    rows_before_a_wide_character,
};
use crate::engine_side::CursorInItsLine;
use crate::failure::Failure;
use crate::reference_side::Reference;
use crate::rewriting::SEQUENCE_THAT_TURNS_THE_JOINING_OFF;
use crate::stand_ins::{Character, StandIns};
use crate::steps::{Act, Step};

const COLUMNS_BETWEEN_STOPS: usize = 8;
const MOST_STOPS: usize = 1_000;
const MOST_ENTRIES_OF_THE_KEYBOARD: usize = 8;
const MOST_KEYBOARD_FLAGS: u16 = 31;
const FURTHER_ROW_OF_A_PROMPT: &[u8] = b"k=s";
const MODE_OF_INSERTING: u16 = 4;
const MODE_OF_WRAPPING: u16 = 7;
const MODE_OF_JOINING: u16 = 2027;
const MODES_OF_THE_SAVED_CURSOR: [u16; 1] = [1048];
const MODES_OF_THE_SAVED_CURSOR_AT_A_SWITCH: [u16; 2] = [1048, 1049];
const ENDS_OF_SAVING: EndsOfTheSavedCursor = EndsOfTheSavedCursor {
    escape: b'7',
    sequence: b's',
    mode: b'h',
};
const ENDS_OF_RESTORING: EndsOfTheSavedCursor = EndsOfTheSavedCursor {
    escape: b'8',
    sequence: b'u',
    mode: b'l',
};
const LETTERS_THAT_BOTH_DRAW_AS_LINES: RangeInclusive<char> = '`'..='~';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MarkedPrompt {
    pub row: u16,
    pub rows_in_the_history: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndOfARow {
    OfItsLine,
    GoesOn,
    GoesOnBehindAGap,
}

impl EndOfARow {
    fn of(row: &Row) -> Self {
        if row.leaves_a_gap() {
            Self::GoesOnBehindAGap
        } else if row.ends_softly() {
            Self::GoesOn
        } else {
            Self::OfItsLine
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Standing {
    pub size: Size,
    pub screen: ScreenInUse,
    pub cursor: Place,
    pub is_a_wrap_pending: bool,
    pub margins: Span,
    pub cursor_is_shown: bool,
    pub input_modes: InputModes,
    pub place_before_the_cursor: Option<Place>,
    pub before_the_cursor: Option<ReadCell>,
    pub under_the_cursor: Option<ReadCell>,
    pub end_of_its_row: EndOfARow,
    pub prompt: Option<MarkedPrompt>,
}

impl Standing {
    #[must_use]
    pub fn of(terminal: &Terminal) -> Self {
        let place_before_the_cursor = terminal.place_of_the_character_before_the_cursor();
        Self {
            size: terminal.size(),
            screen: terminal.screen_in_use(),
            cursor: terminal.cursor(),
            is_a_wrap_pending: terminal.is_a_wrap_pending(),
            margins: terminal.margins(),
            cursor_is_shown: terminal.cursor_look().is_shown,
            input_modes: terminal.input_modes(),
            place_before_the_cursor,
            before_the_cursor: place_before_the_cursor.and_then(|place| terminal.cell(place)),
            under_the_cursor: terminal.cell(terminal.cursor()),
            end_of_its_row: terminal
                .row(terminal.cursor().row)
                .map_or(EndOfARow::OfItsLine, EndOfARow::of),
            prompt: terminal.row_of_the_marked_prompt().map(|row| MarkedPrompt {
                row,
                rows_in_the_history: u16::try_from(terminal.rows_of_the_prompt_in_the_history())
                    .unwrap_or(u16::MAX),
            }),
        }
    }

    #[must_use]
    pub fn margins_hold_every_row(&self) -> bool {
        self.margins.count() == self.size.rows
    }

    #[must_use]
    pub fn row_after_a_line_feed(&self, row: u16) -> u16 {
        let is_the_last = row + 1 == self.margins.end || row + 1 == self.size.rows;
        if is_the_last { row } else { row + 1 }
    }

    #[must_use]
    pub fn wraps_into_its_own_row(&self, row: u16) -> bool {
        row + 1 == self.size.rows && row + 1 != self.margins.end
    }

    #[must_use]
    pub fn is_in_the_last_column(&self) -> bool {
        self.cursor.column + 1 == self.size.columns
    }

    #[must_use]
    pub fn wide_character_before_the_cursor(&self) -> bool {
        self.before_the_cursor
            .is_some_and(|cell| cell.kind == Kind::FirstOfTwo)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UseOfTheAlternateScreen {
    #[default]
    None,
    WithTheCursorCopied,
    WithTheCursorSaved,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Writer {
    Program,
    Comparison,
}

#[derive(Clone, Copy, Debug)]
pub struct WaysToPrint {
    pub wraps: bool,
    pub inserts: bool,
    pub joins_into_clusters: bool,
}

impl Default for WaysToPrint {
    fn default() -> Self {
        Self {
            wraps: true,
            inserts: false,
            joins_into_clusters: true,
        }
    }
}

#[derive(Debug)]
pub struct Trail {
    pub tab_stops: Vec<bool>,
    pub printing: WaysToPrint,
    pub last_character: Option<Character>,
    pub last_code_point_of_the_program: Option<char>,
    pub last_writer_to_the_reference: Writer,
    pub a_prompt_was_marked: bool,
    pub is_at_a_prompt: bool,
    pub last_use_of_the_alternate_screen: UseOfTheAlternateScreen,
    pub the_size_changed_under_the_alternate_screen: bool,
    pub keyboard_at_the_command: Option<Vec<u8>>,
    keyboard_of_the_main_screen: Vec<u8>,
    keyboard_of_the_alternate_screen: Vec<u8>,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            tab_stops: (0..MOST_STOPS).map(has_a_stop_from_the_start).collect(),
            printing: WaysToPrint::default(),
            last_character: None,
            last_code_point_of_the_program: None,
            last_writer_to_the_reference: Writer::Program,
            a_prompt_was_marked: false,
            is_at_a_prompt: false,
            last_use_of_the_alternate_screen: UseOfTheAlternateScreen::default(),
            the_size_changed_under_the_alternate_screen: false,
            keyboard_at_the_command: None,
            keyboard_of_the_main_screen: Vec::new(),
            keyboard_of_the_alternate_screen: Vec::new(),
        }
    }
}

#[must_use]
pub fn has_a_stop_from_the_start(column: usize) -> bool {
    column > 0 && column.is_multiple_of(COLUMNS_BETWEEN_STOPS)
}

#[derive(Debug)]
pub enum Happening {
    Step(Step),
    Size(Size),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Joined {
    pub place: Place,
    pub character: Character,
}

#[derive(Debug)]
pub struct Moment {
    pub happening: Happening,
    pub before: Standing,
    pub after: Standing,
    pub joined_by_the_reference: Option<Joined>,
    pub joins_a_character_of_16_points: bool,
    pub gets_wider_after_a_change_of_the_look: bool,
    pub last_letter_in_the_set_in_force: Option<char>,
    pub the_reference_hides_a_wrap: bool,
    pub last_row_in_use_before_the_size: u16,
    pub rows_of_the_history_before_the_size: usize,
    pub cursor_before_the_size: Option<CursorInItsLine>,
    pub saved_cursor_before_the_size: Option<Place>,
    pub trail: Trail,
    pub look_in_use: String,
    pub stand_ins: StandIns,
    pub rows_before_a_wide_character: Vec<RowBeforeAWideCharacter>,
    pub saved_on_the_alternate_screen: SavedOnTheAlternateScreen,
    pub cursors_behind_the_text: CursorsBehindTheText,
    pub saved_on_the_main_screen: SavedOnTheMainScreen,
}

impl Moment {
    pub fn at_the_start_of(terminal: &Terminal) -> Result<Self, Failure> {
        let standing = Standing::of(terminal);
        Ok(Self {
            happening: Happening::Size(standing.size),
            before: standing,
            after: standing,
            joined_by_the_reference: None,
            joins_a_character_of_16_points: false,
            gets_wider_after_a_change_of_the_look: false,
            last_letter_in_the_set_in_force: None,
            the_reference_hides_a_wrap: false,
            last_row_in_use_before_the_size: 0,
            rows_of_the_history_before_the_size: 0,
            cursor_before_the_size: None,
            saved_cursor_before_the_size: None,
            trail: Trail::default(),
            look_in_use: "0".to_owned(),
            stand_ins: StandIns::new()?,
            rows_before_a_wide_character: Vec::new(),
            saved_on_the_alternate_screen: SavedOnTheAlternateScreen::default(),
            cursors_behind_the_text: CursorsBehindTheText::default(),
            saved_on_the_main_screen: SavedOnTheMainScreen::default(),
        })
    }

    #[must_use]
    pub fn wraps_after_it(&self) -> bool {
        let mut trail = Trail {
            printing: self.trail.printing,
            ..Trail::default()
        };
        if let Some(step) = self.step() {
            for act in &step.acts {
                trail.follow(act, &self.before);
            }
        }
        trail.printing.wraps
    }

    pub fn text_that_shows(&mut self, character: &Character) -> String {
        let output = [self.trail.way_of_joining(), &character.text].concat();
        if !changes_its_width(character)
            && self.stand_ins.characters_after(&output) == [character.clone()]
        {
            character.text.clone()
        } else {
            self.stand_ins.stand_in_for(character)
        }
    }

    #[must_use]
    pub fn step(&self) -> Option<&Step> {
        match &self.happening {
            Happening::Step(step) => Some(step),
            Happening::Size(_) => None,
        }
    }

    #[must_use]
    pub fn shows_a_character(&self) -> bool {
        self.step()
            .is_some_and(|step| step.last_character().is_some())
    }

    #[must_use]
    pub fn sequence(&self) -> Option<(&Sequence, u8)> {
        self.step().and_then(Step::sequence_alone)
    }

    #[must_use]
    pub fn number_of_the_plain_sequence(&self, last: u8) -> Option<u16> {
        let (sequence, found) = self.sequence()?;
        let is_plain = sequence.mark().is_none() && sequence.intermediates().is_empty();
        let has_one_number = match sequence.parameters() {
            [] | [_] => true,
            [_, end] => !end.given,
            _ => false,
        };
        (found == last && is_plain && has_one_number && !has_a_colon(sequence))
            .then(|| number_in(sequence))
    }

    #[must_use]
    pub fn changes_the_columns(&self) -> bool {
        self.step().is_none() && self.before.size.columns != self.after.size.columns
    }

    #[must_use]
    pub fn shows_a_screen_after_a_size(&self) -> bool {
        self.step().is_none()
            || self.after.screen == ScreenInUse::Main
                && self.trail.the_size_changed_under_the_alternate_screen
    }

    #[must_use]
    pub fn enters_the_alternate_screen(&self) -> bool {
        self.before.screen == ScreenInUse::Main && self.after.screen == ScreenInUse::Alternate
    }

    #[must_use]
    pub fn leaves_the_alternate_screen(&self) -> bool {
        self.before.screen == ScreenInUse::Alternate && self.after.screen == ScreenInUse::Main
    }

    #[must_use]
    pub fn letter_that_is_repeated(&self) -> Option<char> {
        self.number_of_the_plain_sequence(b'b')?;
        self.trail
            .last_code_point_of_the_program
            .filter(|letter| LETTERS_THAT_BOTH_DRAW_AS_LINES.contains(letter))
    }

    #[must_use]
    pub fn saves_the_cursor(&self) -> bool {
        self.ends_in_one_of(&ENDS_OF_SAVING)
    }

    #[must_use]
    pub fn restores_the_cursor(&self) -> bool {
        self.ends_in_one_of(&ENDS_OF_RESTORING)
    }

    fn ends_in_one_of(&self, ends: &EndsOfTheSavedCursor) -> bool {
        let modes = if self.before.screen == self.after.screen {
            MODES_OF_THE_SAVED_CURSOR.as_slice()
        } else {
            &MODES_OF_THE_SAVED_CURSOR_AT_A_SWITCH
        };
        self.step()
            .is_some_and(|step| step.acts.iter().any(|act| ends.are_in(act, modes)))
    }

    #[must_use]
    pub fn ends_a_command(&self) -> bool {
        self.step()
            .is_some_and(|step| self.trail.has_a_command_that_ends_in(step))
    }

    pub fn leave_a_trail_of(
        &mut self,
        engine: &Terminal,
        reference: &Reference,
    ) -> Result<(), Failure> {
        self.rows_before_a_wide_character = rows_before_a_wide_character(engine, reference)?;
        self.saved_on_the_alternate_screen = self.saved_on_the_alternate_screen.after(self);
        self.saved_on_the_main_screen = self.saved_on_the_main_screen.after(engine, self)?;
        self.cursors_behind_the_text = self.cursors_behind_the_text.after(engine, self);
        self.leave_a_trail();
        Ok(())
    }

    fn leave_a_trail(&mut self) {
        if self.enters_the_alternate_screen() {
            self.trail.keyboard_of_the_alternate_screen.clear();
            self.trail.last_use_of_the_alternate_screen = self.kind_of_the_entry();
        }
        self.trail.the_size_changed_under_the_alternate_screen = self.after.screen
            == ScreenInUse::Alternate
            && (self.step().is_none() || self.trail.the_size_changed_under_the_alternate_screen);
        match &self.happening {
            Happening::Size(size) => {
                let old = usize::from(self.before.size.columns);
                self.trail.add_stops_in(old, usize::from(size.columns));
            }
            Happening::Step(step) => {
                for act in &step.acts {
                    self.trail.follow(act, &self.before);
                }
                if let Some(cell) = self.after.before_the_cursor
                    && self.shows_a_character()
                    && self.changes_what_stands_before_the_cursor()
                {
                    self.trail.last_character = Some(Character::of(&cell));
                    self.trail.last_code_point_of_the_program = step.last_character();
                    self.trail.last_writer_to_the_reference = Writer::Program;
                }
            }
        }
    }

    #[must_use]
    pub fn changes_what_stands_before_the_cursor(&self) -> bool {
        self.before.before_the_cursor != self.after.before_the_cursor
            || self.before.place_before_the_cursor != self.after.place_before_the_cursor
            || self.before.cursor != self.after.cursor
            || self.before.is_a_wrap_pending != self.after.is_a_wrap_pending
    }

    fn kind_of_the_entry(&self) -> UseOfTheAlternateScreen {
        let first_switch = self.sequence().and_then(|(sequence, _)| {
            sequence
                .parameters()
                .iter()
                .map(|parameter| parameter.value)
                .find(|mode| [47, 1047, 1049].contains(mode))
        });
        if first_switch == Some(1049) {
            UseOfTheAlternateScreen::WithTheCursorSaved
        } else {
            UseOfTheAlternateScreen::WithTheCursorCopied
        }
    }
}

impl Trail {
    #[must_use]
    pub fn stops_after(&self, old: usize, new: usize) -> Vec<bool> {
        self.tab_stops
            .iter()
            .enumerate()
            .take(new)
            .map(|(column, stands)| {
                if column < old {
                    *stands
                } else {
                    has_a_stop_from_the_start(column)
                }
            })
            .collect()
    }

    fn add_stops_in(&mut self, old: usize, new: usize) {
        let stops = self.stops_after(old, new);
        for (stop, stands) in self.tab_stops.iter_mut().zip(stops) {
            *stop = stands;
        }
    }

    fn follow(&mut self, act: &Act, before: &Standing) {
        match act {
            Act::Escape(sequence, last) if sequence.intermediates().is_empty() => match last {
                b'H' => self.set_a_stop(before.cursor.column, true),
                b'c' => self.begin_anew(),
                _ => {}
            },
            Act::ControlSequence(sequence, _) if has_a_colon(sequence) => {}
            Act::ControlSequence(sequence, b'g') => {
                self.clear_stops(sequence, before.cursor.column);
            }
            Act::ControlSequence(sequence, b'u') => {
                self.follow_the_keyboard(sequence, before.screen);
            }
            Act::ControlSequence(sequence, last) => self.follow_the_modes(sequence, *last),
            Act::Osc(string) => self.follow_a_mark(string),
            Act::Character(_)
            | Act::Control(_)
            | Act::Escape(_, _)
            | Act::Dcs(_)
            | Act::IgnoredString
            | Act::StringCutOff
            | Act::SequenceCutOffByAByte => {}
        }
    }

    #[must_use]
    pub fn has_a_command_that_ends_in(&self, step: &Step) -> bool {
        self.keyboard_at_the_command.is_some()
            && step
                .last_osc()
                .is_some_and(|string| mark_in(string) == Some(Mark::EndOfACommand))
    }

    #[must_use]
    pub fn switch_back_to_the_main_screen(&self) -> &'static [u8] {
        match self.last_use_of_the_alternate_screen {
            UseOfTheAlternateScreen::WithTheCursorSaved => b"\x1B[?1049l",
            UseOfTheAlternateScreen::WithTheCursorCopied | UseOfTheAlternateScreen::None => {
                b"\x1B[?47l"
            }
        }
    }

    #[must_use]
    pub fn way_of_joining(&self) -> &'static str {
        if self.printing.joins_into_clusters {
            ""
        } else {
            SEQUENCE_THAT_TURNS_THE_JOINING_OFF
        }
    }

    fn begin_anew(&mut self) {
        *self = Self {
            last_use_of_the_alternate_screen: self.last_use_of_the_alternate_screen,
            ..Self::default()
        };
    }

    fn set_a_stop(&mut self, column: u16, stands: bool) {
        if let Some(stop) = self.tab_stops.get_mut(usize::from(column)) {
            *stop = stands;
        }
    }

    fn clear_stops(&mut self, sequence: &Sequence, column: u16) {
        if sequence.mark().is_some() || !sequence.intermediates().is_empty() {
            return;
        }
        match number_in(sequence) {
            0 => self.set_a_stop(column, false),
            3 => self.tab_stops.fill(false),
            _ => {}
        }
    }

    fn follow_the_modes(&mut self, sequence: &Sequence, last: u8) {
        let names = |mode| {
            sequence
                .parameters()
                .iter()
                .any(|parameter| parameter.value == mode)
        };
        match (sequence.mark(), sequence.intermediates(), last) {
            (None, [b'!'], b'p') if sequence.parameters().is_empty() => {
                self.printing.wraps = true;
                self.printing.inserts = false;
            }
            (None, [], b'h' | b'l') if names(MODE_OF_INSERTING) => {
                self.printing.inserts = last == b'h';
            }
            (Some(b'?'), [], b'h' | b'l') => {
                if names(MODE_OF_WRAPPING) {
                    self.printing.wraps = last == b'h';
                }
                if names(MODE_OF_JOINING) {
                    self.printing.joins_into_clusters = last == b'h';
                }
            }
            _ => {}
        }
    }

    fn follow_the_keyboard(&mut self, sequence: &Sequence, screen: ScreenInUse) {
        let (Some(mark @ (b'<' | b'=' | b'>')), []) = (sequence.mark(), sequence.intermediates())
        else {
            return;
        };
        let stack = match screen {
            ScreenInUse::Main => &mut self.keyboard_of_the_main_screen,
            ScreenInUse::Alternate => &mut self.keyboard_of_the_alternate_screen,
        };
        change_the_keyboard(stack, mark, sequence);
    }

    fn follow_a_mark(&mut self, string: &[u8]) {
        match mark_in(string) {
            Some(Mark::StartOfACommand) => {
                self.keyboard_at_the_command = Some(self.keyboard_of_the_main_screen.clone());
            }
            Some(Mark::EndOfACommand) => {
                if let Some(keyboard) = self.keyboard_at_the_command.take() {
                    self.keyboard_of_the_main_screen = keyboard;
                }
            }
            None => {}
        }
        let marks = |letters: &[u8]| {
            string
                .strip_prefix(b"133;")
                .and_then(<[u8]>::first)
                .is_some_and(|letter| letters.contains(letter))
        };
        self.a_prompt_was_marked |= marks(b"A");
        self.is_at_a_prompt = marks(b"AB") || self.is_at_a_prompt && !marks(b"CD");
    }
}

fn change_the_keyboard(stack: &mut Vec<u8>, mark: u8, sequence: &Sequence) {
    let first = number_in(sequence);
    if mark == b'<' {
        let left = stack.len().saturating_sub(usize::from(first.max(1)));
        stack.truncate(left);
        return;
    }
    let Some(flags) = u8::try_from(first)
        .ok()
        .filter(|flags| u16::from(*flags) <= MOST_KEYBOARD_FLAGS)
    else {
        return;
    };
    if mark == b'>' {
        if stack.len() == MOST_ENTRIES_OF_THE_KEYBOARD {
            stack.remove(0);
        }
        stack.push(flags);
        return;
    }
    let held = stack.last().copied().unwrap_or(0);
    let way = sequence
        .parameters()
        .get(1)
        .map_or(1, |parameter| parameter.value.max(1));
    let changed = match way {
        1 => flags,
        2 => held | flags,
        3 => held & !flags,
        _ => return,
    };
    if stack.is_empty() {
        stack.push(changed);
    } else if let Some(entry) = stack.last_mut() {
        *entry = changed;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    StartOfACommand,
    EndOfACommand,
}

fn mark_in(string: &[u8]) -> Option<Mark> {
    let mut parts = string.strip_prefix(b"133;")?.split(|byte| *byte == b';');
    match parts.next()? {
        b"C" => Some(Mark::StartOfACommand),
        b"D" => Some(Mark::EndOfACommand),
        b"A" => parts
            .all(|part| part != FURTHER_ROW_OF_A_PROMPT)
            .then_some(Mark::EndOfACommand),
        _ => None,
    }
}

#[derive(Debug)]
struct EndsOfTheSavedCursor {
    escape: u8,
    sequence: u8,
    mode: u8,
}

impl EndsOfTheSavedCursor {
    fn are_in(&self, act: &Act, modes: &[u16]) -> bool {
        match act {
            Act::Escape(sequence, last) => {
                sequence.intermediates().is_empty() && *last == self.escape
            }
            Act::ControlSequence(sequence, last) => {
                match (sequence.mark(), sequence.intermediates()) {
                    (None, []) => *last == self.sequence,
                    (Some(b'?'), []) => {
                        *last == self.mode
                            && sequence
                                .parameters()
                                .iter()
                                .any(|mode| modes.contains(&mode.value))
                    }
                    _ => false,
                }
            }
            Act::Character(_)
            | Act::Control(_)
            | Act::Osc(_)
            | Act::Dcs(_)
            | Act::IgnoredString
            | Act::StringCutOff
            | Act::SequenceCutOffByAByte => false,
        }
    }
}

fn changes_its_width(character: &Character) -> bool {
    let cells = if character.kind == Kind::FirstOfTwo {
        2
    } else {
        1
    };
    let mut points = character.text.chars();
    points
        .next()
        .is_some_and(|first| points.next().is_some() && cells_alone(first) != cells)
}

fn has_a_colon(sequence: &Sequence) -> bool {
    sequence
        .parameters()
        .iter()
        .any(|parameter| parameter.after_a_colon)
}

#[must_use]
pub fn number_in(sequence: &Sequence) -> u16 {
    sequence
        .parameters()
        .first()
        .map_or(0, |parameter| parameter.value)
}
