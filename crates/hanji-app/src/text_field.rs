use std::mem::replace;
use std::ops::Range;

use hanji_configuration::keys::Combination;
use hanji_configuration::pipe::told::{Key, Modifier};
use unicode_segmentation::UnicodeSegmentation;

use crate::keys::table::{
    CODE_OF_BACKSPACE, CODE_OF_DELETE, CODE_OF_END, CODE_OF_HOME, CODE_OF_INSERT,
    CODE_OF_THE_LEFT_ARROW, CODE_OF_THE_RIGHT_ARROW,
};

const MOST_CHANGES_TO_TAKE_BACK: usize = 50;

const TO_THE_START: Reach = (Stride::Whole, Way::Back);
const TO_THE_END: Reach = (Stride::Whole, Way::On);
const TO_THE_START_OF_THE_WORD_BEFORE: Reach = (Stride::StartOfAWord, Way::Back);
const TO_THE_START_OF_THE_NEXT_WORD: Reach = (Stride::StartOfAWord, Way::On);

const COMBINATIONS_OF_EACH_SYSTEM: [(&str, DoesInAField); 6] = [
    ("cmd+v", DoesInAField::Pastes),
    ("cmd+c", DoesInAField::Copies),
    ("cmd+x", DoesInAField::Cuts),
    ("cmd+a", DoesInAField::Edits(Edit::SelectsAll)),
    ("cmd+z", DoesInAField::Edits(Edit::TakesBack)),
    ("cmd+shift+z", DoesInAField::Edits(Edit::DoesAgain)),
];

const COMBINATIONS_OF_WINDOWS: [(&str, DoesInAField); 17] = [
    ("ctrl+v", DoesInAField::Pastes),
    ("ctrl+c", DoesInAField::Copies),
    ("ctrl+x", DoesInAField::Cuts),
    ("ctrl+a", DoesInAField::Edits(Edit::SelectsAll)),
    ("ctrl+z", DoesInAField::Edits(Edit::TakesBack)),
    ("ctrl+y", DoesInAField::Edits(Edit::DoesAgain)),
    ("cmd+z", DoesInAField::Edits(Edit::DoesAgain)),
    (
        "ctrl+left",
        DoesInAField::Edits(Edit::Moves(TO_THE_START_OF_THE_WORD_BEFORE)),
    ),
    (
        "ctrl+right",
        DoesInAField::Edits(Edit::Moves(TO_THE_START_OF_THE_NEXT_WORD)),
    ),
    ("ctrl+home", DoesInAField::Edits(Edit::Moves(TO_THE_START))),
    ("ctrl+end", DoesInAField::Edits(Edit::Moves(TO_THE_END))),
    (
        "ctrl+backspace",
        DoesInAField::Edits(Edit::Deletes(TO_THE_START_OF_THE_WORD_BEFORE)),
    ),
    (
        "ctrl+delete",
        DoesInAField::Edits(Edit::Deletes(TO_THE_START_OF_THE_NEXT_WORD)),
    ),
    (
        "cmd+left",
        DoesInAField::Edits(Edit::Selects(TO_THE_START_OF_THE_WORD_BEFORE)),
    ),
    (
        "cmd+right",
        DoesInAField::Edits(Edit::Selects(TO_THE_START_OF_THE_NEXT_WORD)),
    ),
    ("cmd+home", DoesInAField::Edits(Edit::Selects(TO_THE_START))),
    ("cmd+end", DoesInAField::Edits(Edit::Selects(TO_THE_END))),
];

const MODIFIERS_OF_A_COMBINATION: [Modifier; 4] = [
    Modifier::Shift,
    Modifier::Control,
    Modifier::Option,
    Modifier::Command,
];

const KEYS_OF_INSERT_ON_WINDOWS: [(Modifier, DoesInAField); 2] = [
    (Modifier::Control, DoesInAField::Copies),
    (Modifier::Shift, DoesInAField::Pastes),
];

const ROOM_FOR_WHAT_IS_SOUGHT: Room = Room {
    characters: 200,
    bytes: 3_072,
};

const ROOM_FOR_A_COMMAND_OR_AN_EXPRESSION: Room = Room {
    characters: 1_000,
    bytes: 4_096,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoesInAField {
    Pastes,
    Copies,
    Cuts,
    Edits(Edit),
    Writes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    SelectsAll,
    TakesBack,
    DoesAgain,
    Moves(Reach),
    Selects(Reach),
    Deletes(Reach),
}

fn listed_in(combinations: &[(&str, DoesInAField)], key: &Key) -> Option<DoesInAField> {
    let pressed = Combination::pressed(key)?;
    combinations
        .iter()
        .find(|(written, _)| Combination::written(written) == Ok(pressed))
        .map(|(_, does)| *does)
}

impl DoesInAField {
    #[must_use]
    pub fn of(key: &Key) -> Option<Self> {
        if cfg!(windows) {
            Self::on_windows(key)
        } else {
            Self::on_macos(key)
        }
    }

    #[must_use]
    pub fn on_windows(key: &Key) -> Option<Self> {
        let is_held_alone = |held: Modifier| {
            MODIFIERS_OF_A_COMBINATION
                .into_iter()
                .all(|one| key.modifiers.hold(one) == (one == held))
        };
        KEYS_OF_INSERT_ON_WINDOWS
            .into_iter()
            .find(|(held, _)| key.code == CODE_OF_INSERT && is_held_alone(*held))
            .map(|(_, does)| does)
            .or_else(|| listed_in(&COMBINATIONS_OF_WINDOWS, key))
            .or_else(|| Self::on_macos(key))
    }

    #[must_use]
    pub fn on_macos(key: &Key) -> Option<Self> {
        if let Some(does) = listed_in(&COMBINATIONS_OF_EACH_SYSTEM, key) {
            return Some(does);
        }
        let is_held = |modifier| key.modifiers.hold(modifier);
        if is_held(Modifier::Control) {
            return None;
        }
        let stride = if is_held(Modifier::Command) {
            Stride::Whole
        } else if is_held(Modifier::Option) {
            Stride::Word
        } else {
            Stride::Character
        };
        let goes = |reach| {
            Some(Self::Edits(if is_held(Modifier::Shift) {
                Edit::Selects(reach)
            } else {
                Edit::Moves(reach)
            }))
        };
        let writes =
            !is_held(Modifier::Command) && key.text.chars().any(|letter| !letter.is_control());
        match key.code {
            CODE_OF_BACKSPACE => Some(Self::Edits(Edit::Deletes((stride, Way::Back)))),
            CODE_OF_DELETE => Some(Self::Edits(Edit::Deletes((stride, Way::On)))),
            CODE_OF_THE_LEFT_ARROW => goes((stride, Way::Back)),
            CODE_OF_THE_RIGHT_ARROW => goes((stride, Way::On)),
            CODE_OF_HOME => goes(TO_THE_START),
            CODE_OF_END => goes(TO_THE_END),
            _ => writes.then_some(Self::Writes),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Back,
    On,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stride {
    Character,
    Word,
    StartOfAWord,
    Whole,
}

pub type Reach = (Stride, Way);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Run {
    OfLetters,
    OfDeletions,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Written {
    text: String,
    anchor: usize,
    cursor: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    pub characters: usize,
    pub bytes: usize,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PartsOfTheField {
    pub has_the_cursor_before_the_selection: bool,
    pub before: String,
    pub selected: String,
    pub composition: String,
    pub after: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TextField {
    room: Room,
    composition: String,
    written: Written,
    before_the_changes: Vec<Written>,
    taken_back: Vec<Written>,
    run: Option<Run>,
    question: Option<u32>,
}

#[must_use]
pub fn first_line_of(text: &str) -> &str {
    text.split(['\n', '\r']).next().unwrap_or_default()
}

impl TextField {
    #[must_use]
    pub fn with_all_selected(text: &str, room: Room) -> Self {
        Self {
            room,
            composition: String::new(),
            written: Written {
                text: text.to_owned(),
                anchor: 0,
                cursor: text.len(),
            },
            before_the_changes: Vec::new(),
            taken_back: Vec::new(),
            run: None,
            question: None,
        }
    }

    #[must_use]
    pub fn for_what_is_sought() -> Self {
        Self::with_all_selected("", ROOM_FOR_WHAT_IS_SOUGHT)
    }

    #[must_use]
    pub fn for_a_command_or_an_expression() -> Self {
        Self::with_all_selected("", ROOM_FOR_A_COMMAND_OR_AN_EXPRESSION)
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.written.text
    }

    fn selected(&self) -> Range<usize> {
        let Written { anchor, cursor, .. } = self.written;
        anchor.min(cursor)..anchor.max(cursor)
    }

    fn part(&self, range: Range<usize>) -> &str {
        self.written.text.get(range).unwrap_or_default()
    }

    #[must_use]
    pub fn parts(&self) -> PartsOfTheField {
        let selected = self.selected();
        PartsOfTheField {
            has_the_cursor_before_the_selection: self.composition.is_empty()
                && self.written.cursor < self.written.anchor,
            before: self.part(0..selected.start).to_owned(),
            selected: if self.composition.is_empty() {
                self.part(selected.clone()).to_owned()
            } else {
                String::new()
            },
            composition: self.composition.clone(),
            after: self.part(selected.end..self.text().len()).to_owned(),
        }
    }

    #[must_use]
    pub fn text_with_the_composition(&self) -> String {
        let PartsOfTheField {
            before,
            selected,
            composition,
            after,
            ..
        } = self.parts();
        [before, selected, composition, after].concat()
    }

    pub fn compose(&mut self, text: &str) {
        text.clone_into(&mut self.composition);
    }

    fn put_the_cursor_at(&mut self, place: usize) {
        self.written.cursor = place;
        self.written.anchor = place;
    }

    fn change(&mut self, run: Option<Run>, changes: impl FnOnce(&mut Self)) {
        let before = self.written.clone();
        changes(self);
        if self.written.text == before.text {
            return;
        }
        let goes_on = run.is_some() && self.run == run;
        if !goes_on {
            self.before_the_changes.push(before);
        }
        if self.before_the_changes.len() > MOST_CHANGES_TO_TAKE_BACK {
            self.before_the_changes.remove(0);
        }
        self.taken_back.clear();
        self.run = run;
    }

    fn take_back(&mut self) {
        self.run = None;
        if let Some(before) = self.before_the_changes.pop() {
            self.taken_back.push(replace(&mut self.written, before));
        }
    }

    fn do_again(&mut self) {
        self.run = None;
        if let Some(after) = self.taken_back.pop() {
            self.before_the_changes
                .push(replace(&mut self.written, after));
        }
    }

    pub fn insert(&mut self, typed: &str) {
        self.change(Some(Run::OfLetters), |field| field.put_in(typed));
    }

    fn put_in(&mut self, typed: &str) {
        self.composition.clear();
        let selected = self.selected();
        let after = self.part(selected.end..self.text().len()).to_owned();
        let mut before = self.part(0..selected.start).to_owned();
        let whole = |before: &str, one: &str| format!("{before}{one}{after}");
        for one in typed.graphemes(true) {
            if one.chars().any(char::is_control) {
                continue;
            }
            let longer = whole(&before, one);
            if longer.len() > self.room.bytes
                || longer.graphemes(true).count() > self.room.characters
            {
                break;
            }
            before.push_str(one);
        }
        self.written.text = whole(&before, "");
        self.put_the_cursor_at(before.len());
    }

    pub const fn wait_for_the_answer_to(&mut self, question: u32) {
        self.question = Some(question);
    }

    #[must_use]
    pub const fn question(&self) -> Option<u32> {
        self.question
    }

    pub fn paste(&mut self, text: &str) {
        self.change(None, |field| field.put_in(first_line_of(text)));
    }

    fn place_after(&self, reach: Reach) -> usize {
        let cursor = self.written.cursor;
        let before = self.part(0..cursor);
        let after = self.part(cursor..self.text().len());
        let is_a_word = |segment: &str| segment.chars().any(char::is_alphanumeric);
        match reach {
            (Stride::Whole, Way::Back) => 0,
            (Stride::Whole, Way::On) => self.text().len(),
            (Stride::Character, Way::Back) => before
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(place, _)| place),
            (Stride::Character, Way::On) => {
                cursor + after.graphemes(true).next().map_or(0, str::len)
            }
            (Stride::Word | Stride::StartOfAWord, Way::Back) => before
                .split_word_bound_indices()
                .rfind(|(_, segment)| is_a_word(segment))
                .map_or(0, |(place, _)| place),
            (Stride::Word, Way::On) => after
                .split_word_bound_indices()
                .find(|(_, segment)| is_a_word(segment))
                .map_or(self.text().len(), |(place, segment)| {
                    cursor + place + segment.len()
                }),
            (Stride::StartOfAWord, Way::On) => after
                .split_word_bound_indices()
                .find(|(place, segment)| *place > 0 && is_a_word(segment))
                .map_or(self.text().len(), |(place, _)| cursor + place),
        }
    }

    fn delete(&mut self, reach: Reach) {
        self.change(Some(Run::OfDeletions), |field| {
            if field.selected().is_empty() {
                field.written.cursor = field.place_after(reach);
            }
            let selected = field.selected();
            field.put_the_cursor_at(selected.start);
            field.written.text.replace_range(selected, "");
        });
    }

    fn select_to(&mut self, reach: Reach) {
        self.run = None;
        self.written.cursor = self.place_after(reach);
    }

    fn move_to(&mut self, reach: Reach) {
        self.run = None;
        let selected = self.selected();
        let is_by_a_character = matches!(reach, (Stride::Character, _));
        self.put_the_cursor_at(match reach {
            (_, Way::Back) if is_by_a_character && !selected.is_empty() => selected.start,
            (_, Way::On) if is_by_a_character && !selected.is_empty() => selected.end,
            (_, Way::Back | Way::On) => self.place_after(reach),
        });
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.part(self.selected())
    }

    pub fn edit(&mut self, edit: Edit) {
        match edit {
            Edit::SelectsAll => self.select_all(),
            Edit::TakesBack => self.take_back(),
            Edit::DoesAgain => self.do_again(),
            Edit::Moves(reach) => self.move_to(reach),
            Edit::Selects(reach) => self.select_to(reach),
            Edit::Deletes(reach) => self.delete(reach),
        }
    }

    fn select_all(&mut self) {
        self.run = None;
        self.written.anchor = 0;
        self.written.cursor = self.text().len();
    }

    pub fn cut(&mut self) -> String {
        let cut = self.selected_text().to_owned();
        self.change(None, |field| field.put_in(""));
        cut
    }
}
