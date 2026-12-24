use std::ops::Range;

use hanji_protocol::numbers::TabNumber;
use unicode_segmentation::UnicodeSegmentation;

use crate::keys::table::{
    CODE_OF_BACKSPACE, CODE_OF_DELETE, CODE_OF_END, CODE_OF_ENTER, CODE_OF_ESCAPE, CODE_OF_HOME,
    CODE_OF_THE_ENTER_OF_THE_KEYPAD, CODE_OF_THE_LEFT_ARROW, CODE_OF_THE_RIGHT_ARROW,
};
use crate::pipe::told::{Key, Modifier};

const MOST_CHARACTERS_OF_A_NAME: usize = 80;
const MOST_BYTES_OF_A_NAME: usize = 1_024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Way {
    Back,
    On,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stride {
    Character,
    Word,
    Whole,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum FieldStep {
    StaysOpen,
    Closes,
    Saves(String),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PartsOfTheField {
    pub before: String,
    pub selected: String,
    pub composition: String,
    pub after: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NameField {
    pub tab: TabNumber,
    pub composition: String,
    name_at_the_start: String,
    text: String,
    anchor: usize,
    cursor: usize,
}

impl NameField {
    #[must_use]
    pub fn of(tab: TabNumber, name: &str) -> Self {
        Self {
            tab,
            composition: String::new(),
            name_at_the_start: name.to_owned(),
            text: name.to_owned(),
            anchor: 0,
            cursor: name.len(),
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    fn selected(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn part(&self, range: Range<usize>) -> &str {
        self.text.get(range).unwrap_or_default()
    }

    #[must_use]
    pub fn parts(&self) -> PartsOfTheField {
        let selected = self.selected();
        PartsOfTheField {
            before: self.part(0..selected.start).to_owned(),
            selected: if self.composition.is_empty() {
                self.part(selected.clone()).to_owned()
            } else {
                String::new()
            },
            composition: self.composition.clone(),
            after: self.part(selected.end..self.text.len()).to_owned(),
        }
    }

    fn put_the_cursor_at(&mut self, place: usize) {
        self.cursor = place;
        self.anchor = place;
    }

    pub fn insert(&mut self, typed: &str) {
        self.composition.clear();
        let selected = self.selected();
        let after = self.part(selected.end..self.text.len()).to_owned();
        let mut before = self.part(0..selected.start).to_owned();
        let whole = |before: &str, one: &str| format!("{before}{one}{after}");
        for one in typed.graphemes(true) {
            if one.chars().any(char::is_control) {
                continue;
            }
            let longer = whole(&before, one);
            if longer.len() > MOST_BYTES_OF_A_NAME
                || longer.graphemes(true).count() > MOST_CHARACTERS_OF_A_NAME
            {
                break;
            }
            before.push_str(one);
        }
        self.text = whole(&before, "");
        self.put_the_cursor_at(before.len());
    }

    fn place_after_a(&self, stride: Stride, way: Way) -> usize {
        let before = self.part(0..self.cursor);
        let after = self.part(self.cursor..self.text.len());
        let is_a_word = |segment: &str| segment.chars().any(char::is_alphanumeric);
        match (stride, way) {
            (Stride::Whole, Way::Back) => 0,
            (Stride::Whole, Way::On) => self.text.len(),
            (Stride::Character, Way::Back) => before
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(place, _)| place),
            (Stride::Character, Way::On) => {
                self.cursor + after.graphemes(true).next().map_or(0, str::len)
            }
            (Stride::Word, Way::Back) => before
                .split_word_bound_indices()
                .rfind(|(_, segment)| is_a_word(segment))
                .map_or(0, |(place, _)| place),
            (Stride::Word, Way::On) => after
                .split_word_bound_indices()
                .find(|(_, segment)| is_a_word(segment))
                .map_or(self.text.len(), |(place, segment)| {
                    self.cursor + place + segment.len()
                }),
        }
    }

    fn remove(&mut self, stride: Stride, way: Way) {
        if self.selected().is_empty() {
            self.cursor = self.place_after_a(stride, way);
        }
        let selected = self.selected();
        self.put_the_cursor_at(selected.start);
        self.text.replace_range(selected, "");
    }

    fn move_the_cursor(&mut self, (stride, way): (Stride, Way), selects: bool) {
        let selected = self.selected();
        if selects {
            self.cursor = self.place_after_a(stride, way);
        } else if stride == Stride::Character && !selected.is_empty() {
            self.put_the_cursor_at(match way {
                Way::Back => selected.start,
                Way::On => selected.end,
            });
        } else {
            self.put_the_cursor_at(self.place_after_a(stride, way));
        }
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.part(self.selected())
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    fn end(&self) -> FieldStep {
        if self.text == self.name_at_the_start {
            FieldStep::Closes
        } else {
            FieldStep::Saves(self.text.clone())
        }
    }

    pub fn press(&mut self, key: &Key) -> FieldStep {
        let is_held = |modifier| key.modifiers.hold(modifier);
        let stride = if is_held(Modifier::Command) {
            Stride::Whole
        } else if is_held(Modifier::Option) {
            Stride::Word
        } else {
            Stride::Character
        };
        let selects = is_held(Modifier::Shift);
        match key.code {
            CODE_OF_ENTER | CODE_OF_THE_ENTER_OF_THE_KEYPAD
                if !is_held(Modifier::Command) && !is_held(Modifier::Option) =>
            {
                return self.end();
            }
            CODE_OF_ESCAPE => return FieldStep::Closes,
            CODE_OF_BACKSPACE => self.remove(stride, Way::Back),
            CODE_OF_DELETE => self.remove(stride, Way::On),
            CODE_OF_THE_LEFT_ARROW => self.move_the_cursor((stride, Way::Back), selects),
            CODE_OF_THE_RIGHT_ARROW => self.move_the_cursor((stride, Way::On), selects),
            CODE_OF_HOME => self.move_the_cursor((Stride::Whole, Way::Back), selects),
            CODE_OF_END => self.move_the_cursor((Stride::Whole, Way::On), selects),
            _ if is_held(Modifier::Command) || is_held(Modifier::Control) => {}
            _ => self.insert(&key.text),
        }
        FieldStep::StaysOpen
    }
}
