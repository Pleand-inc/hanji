use hanji_lisp::{Data, Kind};

use crate::complaint::{Complaint, found};
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::OFF;
use crate::lines::reading::Word;

pub(super) fn told(word: &Word) -> String {
    if word.is_quoted {
        found(&Data::Text(word.text.clone()))
    } else {
        format!("`{}`", found(&Data::Symbol(word.text.clone())))
    }
}

pub(super) fn is_off(word: &Word) -> bool {
    !word.is_quoted && word.text == OFF
}

pub(super) fn check_that_no_quotes_hold(word: &Word, what: &str) -> Result<(), Box<LeftOut>> {
    if !word.is_quoted {
        return Ok(());
    }
    Err(LeftOut::at(
        &word.place,
        Complaint::new(Kind::Type, "a word in quotes is a text and nothing else")
            .expecting(format!("{what}, without quotes"))
            .finding(told(word)),
    ))
}

pub(super) fn wrong_count(
    named: &Word,
    (values, most): (&[Word], usize),
    expected: &str,
) -> Box<LeftOut> {
    let one_too_many = values.get(most);
    let at = one_too_many.or_else(|| values.last()).unwrap_or(named);
    LeftOut::at(
        &at.place,
        Complaint::new(Kind::Arguments, format!("{} takes {expected}", told(named)))
            .expecting(expected)
            .finding(match values.len() {
                0 => "nothing".to_owned(),
                1 => "one word".to_owned(),
                count => format!("{count} words"),
            }),
    )
}

pub(super) fn only_word_without_quotes(
    named: &Word,
    values: &[Word],
    expected: &str,
) -> Result<Word, Box<LeftOut>> {
    let [only] = values else {
        return Err(wrong_count(named, (values, 1), expected));
    };
    check_that_no_quotes_hold(only, expected)?;
    Ok(only.clone())
}

pub(super) fn wrong_value(named: &Word, value: &Word, expected: &str) -> Box<LeftOut> {
    LeftOut::at(
        &value.place,
        Complaint::new(
            Kind::Value,
            format!("{} does not take {}", told(named), told(value)),
        )
        .expecting(expected)
        .finding(told(value)),
    )
}
