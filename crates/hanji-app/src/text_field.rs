use std::ops::Range;

use hanji_configuration::keys::Combination;
use hanji_configuration::pipe::told::{Key, Modifier};
use unicode_segmentation::UnicodeSegmentation;

use crate::keys::table::{
    CODE_OF_BACKSPACE, CODE_OF_DELETE, CODE_OF_END, CODE_OF_HOME, CODE_OF_THE_LEFT_ARROW,
    CODE_OF_THE_RIGHT_ARROW,
};

const CODES_THAT_EDIT: [u16; 6] = [
    CODE_OF_BACKSPACE,
    CODE_OF_DELETE,
    CODE_OF_THE_LEFT_ARROW,
    CODE_OF_THE_RIGHT_ARROW,
    CODE_OF_HOME,
    CODE_OF_END,
];

const COMBINATIONS_OF_A_FIELD: [(&str, DoesInAField); 4] = [
    ("cmd+v", DoesInAField::Pastes),
    ("cmd+c", DoesInAField::Copies),
    ("cmd+x", DoesInAField::Cuts),
    ("cmd+a", DoesInAField::SelectsAll),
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
    SelectsAll,
    Edits,
}

impl DoesInAField {
    #[must_use]
    pub fn of(key: &Key) -> Option<Self> {
        Self::of_a_combination(key).or_else(|| TextField::uses(key).then_some(Self::Edits))
    }

    fn of_a_combination(key: &Key) -> Option<Self> {
        let pressed = Combination::pressed(key)?;
        COMBINATIONS_OF_A_FIELD
            .into_iter()
            .find(|(written, _)| Combination::written(written) == Ok(pressed))
            .map(|(_, does)| does)
    }
}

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    pub characters: usize,
    pub bytes: usize,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PartsOfTheField {
    pub before: String,
    pub selected: String,
    pub composition: String,
    pub after: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TextField {
    room: Room,
    composition: String,
    text: String,
    anchor: usize,
    cursor: usize,
}

impl TextField {
    #[must_use]
    pub fn with_all_selected(text: &str, room: Room) -> Self {
        Self {
            room,
            composition: String::new(),
            text: text.to_owned(),
            anchor: 0,
            cursor: text.len(),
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

    #[must_use]
    pub fn text_with_the_composition(&self) -> String {
        let PartsOfTheField {
            before,
            selected,
            composition,
            after,
        } = self.parts();
        [before, selected, composition, after].concat()
    }

    pub fn compose(&mut self, text: &str) {
        text.clone_into(&mut self.composition);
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
            if longer.len() > self.room.bytes
                || longer.graphemes(true).count() > self.room.characters
            {
                break;
            }
            before.push_str(one);
        }
        self.text = whole(&before, "");
        self.put_the_cursor_at(before.len());
    }

    pub fn insert_the_first_line_of(&mut self, text: &str) {
        self.insert(text.split(['\n', '\r']).next().unwrap_or_default());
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

    pub fn cut(&mut self) -> String {
        let cut = self.selected_text().to_owned();
        self.insert("");
        cut
    }

    #[must_use]
    pub fn uses(key: &Key) -> bool {
        let is_with_command = key.modifiers.hold(Modifier::Command);
        let writes = !is_with_command && key.text.chars().any(|letter| !letter.is_control());
        !key.modifiers.hold(Modifier::Control) && (CODES_THAT_EDIT.contains(&key.code) || writes)
    }

    pub fn press(&mut self, key: &Key) {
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
            CODE_OF_BACKSPACE => self.remove(stride, Way::Back),
            CODE_OF_DELETE => self.remove(stride, Way::On),
            CODE_OF_THE_LEFT_ARROW => self.move_the_cursor((stride, Way::Back), selects),
            CODE_OF_THE_RIGHT_ARROW => self.move_the_cursor((stride, Way::On), selects),
            CODE_OF_HOME => self.move_the_cursor((Stride::Whole, Way::Back), selects),
            CODE_OF_END => self.move_the_cursor((Stride::Whole, Way::On), selects),
            _ if is_held(Modifier::Command) || is_held(Modifier::Control) => {}
            _ => self.insert(&key.text),
        }
    }
}
