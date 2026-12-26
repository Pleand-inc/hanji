use std::cmp::Reverse;

use hanji_configuration::color::color_in;
use hanji_configuration::numbers::length_in;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_lisp::{Place, Read, ReadForm, read_forms};

use crate::appearances::APPEARANCES;
use crate::default_configuration::FILE_OF_THE_TOKENS;
use crate::examples::NotBuilt;
use crate::tokens::fault::TokenFault;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TableName {
    LightColors,
    DarkColors,
    Sizes,
}

impl TableName {
    pub const ALL: [Self; 3] = [Self::LightColors, Self::DarkColors, Self::Sizes];

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::LightColors => "light-colors",
            Self::DarkColors => "dark-colors",
            Self::Sizes => "sizes",
        }
    }

    #[must_use]
    pub fn holds_colors(self) -> bool {
        match self {
            Self::LightColors | Self::DarkColors => true,
            Self::Sizes => false,
        }
    }

    #[must_use]
    pub fn of_the_colors_in(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self::LightColors,
            Appearance::Dark => Self::DarkColors,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WrittenValue {
    Color(Color),
    Number(f32),
    Percent(f32),
}

impl WrittenValue {
    fn is_a_color(self) -> bool {
        match self {
            Self::Color(_) => true,
            Self::Number(_) | Self::Percent(_) => false,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct WrittenToken {
    pub name: String,
    pub table: TableName,
    pub value: Option<WrittenValue>,
    pub place: Place,
}

impl WrittenToken {
    fn fault(&self) -> Option<TokenFault> {
        let Self {
            name, table, place, ..
        } = self;
        match self.value {
            None => Some(TokenFault::NotWritten {
                token: name.clone(),
                place: place.clone(),
            }),
            Some(value) if value.is_a_color() != table.holds_colors() => {
                Some(TokenFault::InAnotherTable {
                    token: name.clone(),
                    place: place.clone(),
                })
            }
            Some(_) => None,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct WrittenTokens {
    pub all: Vec<WrittenToken>,
    unread: Vec<TokenFault>,
    text: String,
}

fn atom_written(form: &ReadForm) -> Option<WrittenValue> {
    let Read::Atom(data) = &form.read else {
        return None;
    };
    let color = color_in(data).ok().map(WrittenValue::Color);
    color.or_else(|| length_in(data).map(WrittenValue::Number))
}

fn percent_written(form: &ReadForm) -> Option<WrittenValue> {
    let [quote, list] = form.forms() else {
        return None;
    };
    let [percent, number] = list.forms() else {
        return None;
    };
    let is_one = quote.symbol() == Some("quote") && percent.symbol() == Some("percent");
    match atom_written(number).filter(|_| is_one)? {
        WrittenValue::Number(number) => Some(WrittenValue::Percent(number)),
        WrittenValue::Color(_) | WrittenValue::Percent(_) => None,
    }
}

fn table_in(form: &ReadForm) -> Option<(TableName, &[ReadForm])> {
    let [define, name, table] = form.forms() else {
        return None;
    };
    let [head, entries @ ..] = table.forms() else {
        return None;
    };
    let name = name.symbol()?;
    let mut names = TableName::ALL.into_iter();
    let table = names.find(|table| table.word() == name)?;
    let is_one = define.symbol() == Some("define") && head.symbol() == Some("table");
    is_one.then_some((table, entries))
}

fn token_in(table: TableName, entry: &[ReadForm]) -> Option<WrittenToken> {
    let [name, value] = entry else {
        return None;
    };
    Some(WrittenToken {
        name: name.symbol()?.strip_prefix(':')?.to_owned(),
        table,
        value: atom_written(value).or_else(|| percent_written(value)),
        place: value.place.clone(),
    })
}

fn offset_in(text: &str, (line, column): (u32, u32)) -> usize {
    let mut left = column;
    let mut lines_before = line.saturating_sub(1);
    let before = text.chars().take_while(|letter| {
        if lines_before == 0 {
            left = left.saturating_sub(1);
            return left > 0;
        }
        lines_before -= u32::from(*letter == '\n');
        true
    });
    before.map(char::len_utf8).sum()
}

impl WrittenTokens {
    pub fn of(shipped: &Shipped) -> Result<Self, NotBuilt> {
        let mut files = shipped.files.iter();
        let file = files.find(|file| file.name == FILE_OF_THE_TOKENS);
        let text = file.map_or_default(|file| file.text.clone());
        let forms = read_forms(FILE_OF_THE_TOKENS, &text).map_err(NotBuilt::NotRead)?;
        let mut all = Vec::new();
        let mut unread = Vec::new();
        let mut found = Vec::new();
        for form in forms {
            let Some((table, entries)) = table_in(&form) else {
                unread.push(TokenFault::OutsideTheTables(form.place));
                continue;
            };
            found.push(table);
            for entry in entries.chunks(2) {
                match token_in(table, entry) {
                    Some(token) => all.push(token),
                    None => unread.push(TokenFault::OutsideTheTables(form.place.clone())),
                }
            }
        }
        let missing = TableName::ALL.into_iter();
        let missing = missing.filter(|table| !found.contains(table));
        unread.extend(missing.map(TokenFault::TableMissing));
        Ok(Self { all, unread, text })
    }

    #[must_use]
    pub fn names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for token in &self.all {
            if !names.contains(&token.name) {
                names.push(token.name.clone());
            }
        }
        names
    }

    #[must_use]
    pub fn token(&self, name: &str, table: TableName) -> Option<&WrittenToken> {
        let mut all = self.all.iter();
        all.find(|token| token.name == name && token.table == table)
    }

    #[must_use]
    pub fn color(&self, name: &str, appearance: Appearance) -> Option<Color> {
        let table = TableName::of_the_colors_in(appearance);
        match self.token(name, table)?.value? {
            WrittenValue::Color(color) => Some(color),
            WrittenValue::Number(_) | WrittenValue::Percent(_) => None,
        }
    }

    #[must_use]
    pub fn put_into(
        &self,
        shipped: &Shipped,
        value_for: impl Fn(&WrittenToken) -> Option<String>,
    ) -> Shipped {
        let mut text = self.text.clone();
        let mut tokens: Vec<&WrittenToken> = self.all.iter().collect();
        tokens.sort_by_key(|token| Reverse((token.place.line, token.place.column)));
        for token in tokens {
            if let Some(value) = value_for(token) {
                let place = &token.place;
                let start = offset_in(&self.text, (place.line, place.column));
                let end = offset_in(&self.text, (place.end_line, place.end_column));
                text.replace_range(start..end, &value);
            }
        }
        let shipped = shipped.clone();
        shipped
            .with_the_text(FILE_OF_THE_TOKENS, &text)
            .unwrap_or_default()
    }

    #[must_use]
    pub fn faults(&self) -> Vec<TokenFault> {
        let mut faults = self.unread.clone();
        faults.extend(self.all.iter().filter_map(WrittenToken::fault));
        for name in self.names() {
            let held = APPEARANCES.map(|appearance| {
                let table = TableName::of_the_colors_in(appearance);
                self.token(&name, table).is_some()
            });
            if let [true, false] | [false, true] = held {
                faults.push(TokenFault::InOneTableOfColors(name));
            }
        }
        faults
    }
}
