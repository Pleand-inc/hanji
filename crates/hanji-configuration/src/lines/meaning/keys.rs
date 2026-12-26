use hanji_lisp::{Data, Kind};

use crate::complaint::Complaint;
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::words::{check_that_no_quotes_hold, told, wrong_count};
use crate::lines::meaning::{Act, ArgumentOfAKey, MeantLine};
use crate::lines::number::{ReadNumber, number_in};
use crate::lines::reading::{Line, Word};

const A_KEY: &str = "a key";
const A_KEY_AND_ITS_COMMAND: &str = "a key and a command, with the arguments of the command";

fn argument_in(word: &Word) -> Result<ArgumentOfAKey, Box<LeftOut>> {
    let read = if word.is_quoted {
        ReadNumber::IsNone
    } else {
        number_in(&word.text)
    };
    let data = match read {
        ReadNumber::Is { data, .. } => data,
        ReadNumber::IsNone => Data::Text(word.text.clone()),
        ReadNumber::DoesNotFit => {
            return Err(LeftOut::at(
                &word.place,
                Complaint::new(
                    Kind::Number,
                    format!("the number {} does not fit", told(word)),
                )
                .expecting("an integer of 64 bits or a finite decimal")
                .finding(told(word)),
            ));
        }
    };
    Ok(ArgumentOfAKey {
        data,
        place: word.place.clone(),
    })
}

pub(super) fn binding_in(line: &Line) -> Result<MeantLine, Box<LeftOut>> {
    let words = line.rest.as_slice();
    let [key, command, arguments @ ..] = words else {
        let count = (words, words.len());
        return Err(wrong_count(&line.first, count, A_KEY_AND_ITS_COMMAND));
    };
    check_that_no_quotes_hold(key, A_KEY)?;
    check_that_no_quotes_hold(command, "the name of a command")?;
    Ok(MeantLine {
        act: Act::Binds {
            key: key.clone(),
            command: command.clone(),
            arguments: arguments
                .iter()
                .map(argument_in)
                .collect::<Result<_, _>>()?,
        },
        starts_at: line.first.place.clone(),
        named_at: key.place.clone(),
    })
}

pub(super) fn unbinding_in(line: &Line) -> Result<MeantLine, Box<LeftOut>> {
    let [key] = line.rest.as_slice() else {
        return Err(wrong_count(&line.first, (&line.rest, 1), "one key"));
    };
    check_that_no_quotes_hold(key, A_KEY)?;
    Ok(MeantLine {
        act: Act::Unbinds { key: key.clone() },
        starts_at: line.first.place.clone(),
        named_at: key.place.clone(),
    })
}
