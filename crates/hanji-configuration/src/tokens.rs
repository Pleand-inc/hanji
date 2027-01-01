use hanji_lisp::{Data, Read, ReadForm, read_forms};

use crate::lines::meaning::{TakenByAToken, ValueOfAToken};
use crate::numbers::digits_of;
use crate::offers::range_taken_by;
use crate::sheet::MOST_POINTS_OF_A_NODE;
use crate::shipped::{Shipped, SourceFile};

const FILE_OF_THE_TOKENS: &str = "tokens.scm";
const TABLE_OF_THE_LIGHT_COLORS: &str = "light-colors";
const TABLE_OF_THE_DARK_COLORS: &str = "dark-colors";
const TABLE_OF_THE_SIZES: &str = "sizes";
const PERCENT: &str = "percent";
const PANEL: &str = "color-background-panel";
const SHOWN_TAB: &str = "color-background-shown";
const GROUNDS_OF_THE_SETTINGS: [(&str, &str); 4] = [
    ("color-background-page", PANEL),
    ("color-background-raised", PANEL),
    ("color-background-track", PANEL),
    ("color-background-thumb", SHOWN_TAB),
];

#[derive(Clone, PartialEq, Debug)]
enum WrittenValue {
    Color(String),
    Number(Data),
    Percentage(Data),
}

type Table = Vec<(String, WrittenValue)>;

#[derive(Clone, PartialEq, Debug)]
pub struct Tokens {
    light: Table,
    dark: Table,
    sizes: Table,
}

fn value_in(form: &ReadForm) -> Option<WrittenValue> {
    match &form.read {
        Read::Atom(Data::Text(color)) => Some(WrittenValue::Color(color.clone())),
        Read::Atom(number @ (Data::Integer(_) | Data::Decimal(_))) => {
            Some(WrittenValue::Number(number.clone()))
        }
        Read::Atom(_) => None,
        Read::List(quoted) => {
            let [quote, list] = quoted.as_slice() else {
                return None;
            };
            let [percent, number] = list.forms() else {
                return None;
            };
            let is_one = quote.symbol() == Some("quote") && percent.symbol() == Some(PERCENT);
            match value_in(number).filter(|_| is_one)? {
                WrittenValue::Number(number) => Some(WrittenValue::Percentage(number)),
                WrittenValue::Color(_) | WrittenValue::Percentage(_) => None,
            }
        }
    }
}

fn token_in(entry: &[ReadForm]) -> Option<(String, WrittenValue)> {
    let [name, value] = entry else {
        return None;
    };
    let name = name.symbol()?.strip_prefix(':')?;
    Some((name.to_owned(), value_in(value)?))
}

fn table_named(name: &str, form: &ReadForm) -> Option<Table> {
    let [define, defined, table] = form.forms() else {
        return None;
    };
    let (head, entries) = table.forms().split_first()?;
    let words = [define, defined, head].map(ReadForm::symbol);
    if words != [Some("define"), Some(name), Some("table")] {
        return None;
    }
    entries.chunks(2).map(token_in).collect()
}

fn taken_in_the_place_of((name, value): &(String, WrittenValue)) -> Option<TakenByAToken> {
    let number = |(least, most): (f64, f64)| TakenByAToken::Number { least, most };
    match value {
        WrittenValue::Color(_) => Some(TakenByAToken::Color),
        WrittenValue::Percentage(_) => range_taken_by((PERCENT, "number"))
            .map(|(least, most)| TakenByAToken::Percentage { least, most }),
        WrittenValue::Number(_) => match name.split_once('-')?.0 {
            "text" => range_taken_by(("text", ":size")).map(number),
            "size" => Some(number((0.0, f64::from(MOST_POINTS_OF_A_NODE)))),
            "spacing" => range_taken_by(("row", ":padding")).map(number),
            "radius" => range_taken_by(("row", ":radius")).map(number),
            _ => None,
        },
    }
}

fn put(table: &mut Table, (name, value): (&str, WrittenValue)) {
    if let Some((_, held)) = table.iter_mut().find(|(held, _)| held == name) {
        *held = value;
    }
}

fn written(value: &WrittenValue) -> String {
    match value {
        WrittenValue::Color(color) => format!("{color:?}"),
        WrittenValue::Number(number) => digits_of(number),
        WrittenValue::Percentage(number) => format!("'({PERCENT} {})", digits_of(number)),
    }
}

fn definition_of((name, table): (&str, &Table)) -> String {
    let entries: Vec<String> = table
        .iter()
        .map(|(name, value)| format!("   :{name} {}", written(value)))
        .collect();
    format!("(define {name}\n  (table\n{}))\n", entries.join("\n"))
}

impl Tokens {
    #[must_use]
    pub fn of(shipped: &Shipped) -> Option<Self> {
        let mut files = shipped.files.iter();
        let file = files.find(|file| file.name == FILE_OF_THE_TOKENS)?;
        let forms = read_forms(FILE_OF_THE_TOKENS, &file.text).ok()?;
        let [light, dark, sizes] = forms.as_slice() else {
            return None;
        };
        Some(Self {
            light: table_named(TABLE_OF_THE_LIGHT_COLORS, light)?,
            dark: table_named(TABLE_OF_THE_DARK_COLORS, dark)?,
            sizes: table_named(TABLE_OF_THE_SIZES, sizes)?,
        })
    }

    #[must_use]
    pub fn taken(&self) -> Vec<(String, TakenByAToken)> {
        let tokens = self.light.iter().chain(&self.sizes);
        tokens
            .filter_map(|token| Some((token.0.clone(), taken_in_the_place_of(token)?)))
            .collect()
    }

    #[must_use]
    pub fn values(&self) -> Vec<(String, ValueOfAToken)> {
        let of_the_colors = self.light.iter().zip(&self.dark);
        let colors = of_the_colors.filter_map(|((name, light), (_, dark))| {
            let (WrittenValue::Color(light), WrittenValue::Color(dark)) = (light, dark) else {
                return None;
            };
            let [light, dark] = [light, dark].map(String::clone);
            Some((name.clone(), ValueOfAToken::Colors { light, dark }))
        });
        let sizes = self.sizes.iter().filter_map(|(name, value)| {
            let value = match value {
                WrittenValue::Color(_) => return None,
                WrittenValue::Number(number) => ValueOfAToken::Number(number.clone()),
                WrittenValue::Percentage(number) => ValueOfAToken::Percentage(number.clone()),
            };
            Some((name.clone(), value))
        });
        colors.chain(sizes).collect()
    }

    #[must_use]
    pub fn with(mut self, (name, value): &(String, ValueOfAToken)) -> Self {
        match value {
            ValueOfAToken::Colors { light, dark } => {
                put(&mut self.light, (name, WrittenValue::Color(light.clone())));
                put(&mut self.dark, (name, WrittenValue::Color(dark.clone())));
            }
            ValueOfAToken::Number(number) => {
                put(
                    &mut self.sizes,
                    (name, WrittenValue::Number(number.clone())),
                );
            }
            ValueOfAToken::Percentage(number) => {
                let share = WrittenValue::Percentage(number.clone());
                put(&mut self.sizes, (name, share));
            }
        }
        self
    }

    fn with_the_grounds_that_follow(self, set: &[(String, ValueOfAToken)]) -> Self {
        let is_set = |token: &str| set.iter().any(|(name, _)| name == token);
        if !is_set(PANEL) {
            return self;
        }
        let in_force = self.values();
        let followers = GROUNDS_OF_THE_SETTINGS.into_iter();
        followers
            .filter(|(ground, _)| !is_set(ground))
            .filter_map(|(ground, followed)| {
                let (_, colors) = in_force.iter().find(|(name, _)| name == followed)?;
                Some((ground.to_owned(), colors.clone()))
            })
            .fold(self, |tokens, value| tokens.with(&value))
    }

    #[must_use]
    pub fn text(&self) -> String {
        let tables = [
            (TABLE_OF_THE_LIGHT_COLORS, &self.light),
            (TABLE_OF_THE_DARK_COLORS, &self.dark),
            (TABLE_OF_THE_SIZES, &self.sizes),
        ];
        tables.map(definition_of).join("\n")
    }
}

impl Shipped {
    #[must_use]
    pub fn with_the_tokens(self, values: &[(String, ValueOfAToken)]) -> Self {
        let Some(tokens) = Tokens::of(&self).filter(|_| !values.is_empty()) else {
            return self;
        };
        let set = values.iter().fold(tokens, Tokens::with);
        let text = set.with_the_grounds_that_follow(values).text();
        let files = self.files.into_iter().map(|file| {
            if file.name == FILE_OF_THE_TOKENS {
                SourceFile {
                    text: text.clone(),
                    ..file
                }
            } else {
                file
            }
        });
        Self {
            files: files.collect(),
            claude: self.claude,
        }
    }
}
