use hanji_lisp::Data;
use hanji_protocol::relay::RelayHost;
use hanji_protocol::tabs::MOST_ARGUMENTS_OF_A_COMMAND;

use crate::lines::left_out::LeftOut;
use crate::lines::meaning::TakenByAnOption;
use crate::lines::meaning::words::{is_off, only_word_without_quotes, wrong_count, wrong_value};
use crate::lines::number::{expected_percentage, number_between, percentage_between};
use crate::lines::reading::Word;
use crate::options::{command_in, folder_in};
use crate::relay::FORMS_OF_A_RELAY;

pub(in crate::lines) const ON: &str = "on";
pub(in crate::lines) const OFF: &str = "off";
const A_COMMAND: &str = "a program and its arguments";

fn one_of(words: &[String]) -> String {
    let words: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();
    match words.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [before @ .., last] => format!("{} or {last}", before.join(", ")),
    }
}

fn texts_in(name: &Word, values: &[Word], expected: &str) -> Result<Data, Box<LeftOut>> {
    if values.is_empty() {
        return Err(wrong_count(name, (values, 1), expected));
    }
    let texts = values.iter().map(|word| Data::Text(word.text.clone()));
    Ok(Data::List(texts.collect()))
}

fn command_of(name: &Word, values: &[Word], expected: &str) -> Result<Data, Box<LeftOut>> {
    let command = texts_in(name, values, expected)?;
    match command_in(&command) {
        Ok(_) => Ok(command),
        Err(complaint) => {
            let one_too_many = values.get(MOST_ARGUMENTS_OF_A_COMMAND + 1);
            let at = one_too_many.unwrap_or(name);
            Err(LeftOut::at(&at.place, complaint))
        }
    }
}

fn folder_of(name: &Word, values: &[Word]) -> Result<Data, Box<LeftOut>> {
    let [only] = values else {
        return Err(wrong_count(name, (values, 1), "one folder"));
    };
    let folder = Data::Text(only.text.clone());
    match folder_in(&folder) {
        Ok(_) => Ok(folder),
        Err(complaint) => Err(LeftOut::at(&only.place, complaint)),
    }
}

fn relay_of(name: &Word, values: &[Word]) -> Result<Data, Box<LeftOut>> {
    let expected = format!("{FORMS_OF_A_RELAY}, or `{OFF}` for none");
    let [only] = values else {
        return Err(wrong_count(name, (values, 1), &expected));
    };
    if is_off(only) {
        return Ok(Data::Boolean(false));
    }
    match RelayHost::named_by(&only.text) {
        Some(_) => Ok(Data::Text(only.text.clone())),
        None => Err(wrong_value(name, only, &expected)),
    }
}

pub(super) fn value_in(
    name: &Word,
    values: &[Word],
    takes: &TakenByAnOption,
) -> Result<Data, Box<LeftOut>> {
    match takes {
        TakenByAnOption::Folder => folder_of(name, values),
        TakenByAnOption::Command => command_of(name, values, A_COMMAND),
        TakenByAnOption::CommandOrOff if matches!(values, [only] if is_off(only)) => {
            Ok(Data::Boolean(false))
        }
        TakenByAnOption::CommandOrOff => {
            command_of(name, values, &format!("{A_COMMAND}, or `{OFF}`"))
        }
        TakenByAnOption::Texts => texts_in(name, values, "one text or more"),
        TakenByAnOption::Switch => {
            let expected = one_of(&[ON.to_owned(), OFF.to_owned()]);
            let word = only_word_without_quotes(name, values, &expected)?;
            match word.text.as_str() {
                ON => Ok(Data::Boolean(true)),
                OFF => Ok(Data::Boolean(false)),
                _ => Err(wrong_value(name, &word, &expected)),
            }
        }
        TakenByAnOption::Number { least, most } => {
            let expected = format!("a number from {least} to {most}");
            let word = only_word_without_quotes(name, values, &expected)?;
            number_between(&word.text, (*least, *most))
                .ok_or_else(|| wrong_value(name, &word, &expected))
        }
        TakenByAnOption::Percentage { least, most } => {
            let expected = expected_percentage((*least, *most));
            let word = only_word_without_quotes(name, values, &expected)?;
            percentage_between(&word.text, (*least, *most))
                .ok_or_else(|| wrong_value(name, &word, &expected))
        }
        TakenByAnOption::OneOf(words) => {
            let expected = one_of(words);
            let word = only_word_without_quotes(name, values, &expected)?;
            if words.contains(&word.text) {
                Ok(Data::Symbol(format!(":{}", word.text)))
            } else {
                Err(wrong_value(name, &word, &expected))
            }
        }
        TakenByAnOption::RelayOrOff => relay_of(name, values),
    }
}
