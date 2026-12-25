use hanji_lisp::{Content, Data, Kind, Language, Read, ReadForm, formatted, read_forms};

use crate::configuration::complaint::{Complaint, found};
use crate::configuration::loaded::loaded;
use crate::configuration::loading::{FILE_OF_THE_SETTINGS, ReadFiles};
use crate::configuration::offers::names_of_the_options;
use crate::configuration::shipped::ClaudeCommands;

const FORM: &str = "set-options!";
const QUOTE: &str = "quote";
const TABLE: &str = "table";
const START_OF_A_PROPERTY: char = ':';

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ChosenOptions {
    options: Vec<(String, Data)>,
}

fn property_in(form: &ReadForm) -> Option<String> {
    form.symbol()
        .filter(|word| word.starts_with(START_OF_A_PROPERTY))
        .map(str::to_owned)
}

fn quoted_data(form: &ReadForm) -> Data {
    match &form.read {
        Read::Atom(data) => data.clone(),
        Read::List(forms) => Data::List(forms.iter().map(quoted_data).collect()),
    }
}

fn pairs_in(forms: &[ReadForm]) -> Option<Vec<(String, Data)>> {
    let mut pairs: Vec<(String, Data)> = Vec::new();
    for pair in forms.chunks(2) {
        let [name, value] = pair else {
            return None;
        };
        let name = property_in(name)?;
        if pairs.iter().any(|(held, _)| *held == name) {
            return None;
        }
        pairs.push((name, written_value(value)?));
    }
    Some(pairs)
}

fn written_value(form: &ReadForm) -> Option<Data> {
    match &form.read {
        Read::Atom(Data::Symbol(_)) => property_in(form).map(Data::Symbol),
        Read::Atom(data) => Some(data.clone()),
        Read::List(forms) => {
            let (head, rest) = forms.split_first()?;
            match (head.symbol(), rest) {
                (Some(QUOTE), [quoted]) => Some(quoted_data(quoted)),
                (Some(TABLE), _) => pairs_in(rest).map(Data::Table),
                (_, _) => None,
            }
        }
    }
}

fn text_of(text: &str) -> String {
    let mut written = String::from('"');
    for letter in text.chars() {
        match letter {
            '"' => written.push_str("\\\""),
            '\\' => written.push_str("\\\\"),
            '\n' => written.push_str("\\n"),
            '\t' => written.push_str("\\t"),
            other => written.push(other),
        }
    }
    written.push('"');
    written
}

fn inside_a_quote(data: &Data) -> Option<String> {
    match data {
        Data::Symbol(word) => Some(word.clone()),
        Data::List(items) => {
            let items: Option<Vec<String>> = items.iter().map(inside_a_quote).collect();
            Some(format!("({})", items?.join(" ")))
        }
        Data::Text(text) => Some(text_of(text)),
        Data::Boolean(_) | Data::Integer(_) | Data::Decimal(_) => Some(found(data)),
        Data::Table(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => None,
    }
}

fn as_an_argument(data: &Data) -> Option<String> {
    match data {
        Data::Symbol(word) if word.starts_with(START_OF_A_PROPERTY) => Some(word.clone()),
        Data::Symbol(_) | Data::List(_) => Some(format!("'{}", inside_a_quote(data)?)),
        Data::Table(entries) => {
            let entries: Option<Vec<String>> = entries.iter().map(as_a_pair).collect();
            let words = [TABLE.to_owned()].into_iter().chain(entries?);
            Some(format!("({})", words.collect::<Vec<_>>().join(" ")))
        }
        Data::Boolean(_)
        | Data::Integer(_)
        | Data::Decimal(_)
        | Data::Text(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => inside_a_quote(data),
    }
}

fn as_a_pair((name, value): &(String, Data)) -> Option<String> {
    let name = as_an_argument(&Data::Symbol(name.clone()))?;
    Some(format!("{name} {}", as_an_argument(value)?))
}

impl ChosenOptions {
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let forms = read_forms(FILE_OF_THE_SETTINGS, text).ok()?;
        match forms.as_slice() {
            [] => Some(Self::default()),
            [only] => {
                let (head, rest) = only.forms().split_first()?;
                let options = pairs_in(rest).filter(|_| head.symbol() == Some(FORM))?;
                Some(Self { options })
            }
            [_, _, ..] => None,
        }
    }

    #[must_use]
    pub fn with(self, (name, value): (&str, &Data)) -> Self {
        let mut options = self.options;
        match options.iter_mut().find(|(held, _)| held == name) {
            Some((_, held)) => *held = value.clone(),
            None => options.push((name.to_owned(), value.clone())),
        }
        let order = names_of_the_options();
        options.sort_by_key(|(name, _)| {
            let place = order.iter().position(|known| known == name);
            place.unwrap_or(order.len())
        });
        Self { options }
    }

    #[must_use]
    pub fn text(&self) -> Option<String> {
        let pairs: Option<Vec<String>> = self.options.iter().map(as_a_pair).collect();
        let pairs = pairs?;
        let form = match pairs.as_slice() {
            [] => return Some(String::new()),
            [only] => format!("({FORM} {only})\n"),
            [_, _, ..] => format!("({FORM}\n{})\n", pairs.join("\n")),
        };
        formatted(FILE_OF_THE_SETTINGS, &form).ok()
    }
}

pub fn check_that_the_options_take(
    option: (&str, &Data),
    (language, claude): (&Language, &ClaudeCommands),
) -> Result<(), Complaint> {
    let Some(text) = ChosenOptions::default().with(option).text() else {
        return Err(Complaint::new(
            Kind::Type,
            format!(
                "a file cannot hold {} as the value of an option",
                found(option.1)
            ),
        )
        .expecting("a value that can be written")
        .finding(found(option.1)));
    };
    let read = ReadFiles::read(language, |_| Content::Bytes(text.clone().into_bytes()));
    let tried = read
        .loading
        .and_then(|loading| loaded(loading, claude, &mut Vec::new()));
    match tried {
        Ok(_) => Ok(()),
        Err(failures) => match failures.into_iter().next() {
            Some(failure) => Err(Complaint::new(failure.kind, failure.message)
                .expecting(failure.expected)
                .finding(failure.found)),
            None => Ok(()),
        },
    }
}
