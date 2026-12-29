use hanji_lisp::Data;

#[derive(Clone, PartialEq, Debug)]
pub(super) enum ReadNumber {
    Is { data: Data, size: f64 },
    DoesNotFit,
    IsNone,
}

fn are_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|digit| digit.is_ascii_digit())
}

pub(super) fn number_in(text: &str) -> ReadNumber {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let is_whole = are_digits(unsigned);
    let is_a_decimal = unsigned
        .split_once('.')
        .is_some_and(|(before, after)| are_digits(before) && are_digits(after));
    if !is_whole && !is_a_decimal {
        return ReadNumber::IsNone;
    }
    match (text.parse::<f64>(), text.parse::<i64>()) {
        (Ok(size), Ok(integer)) => ReadNumber::Is {
            data: Data::Integer(integer),
            size,
        },
        (Ok(size), Err(_)) if is_a_decimal && size.is_finite() => ReadNumber::Is {
            data: Data::Decimal(size),
            size,
        },
        (Ok(_) | Err(_), Ok(_) | Err(_)) => ReadNumber::DoesNotFit,
    }
}

pub(super) const MARK_OF_A_PERCENTAGE: char = '%';

pub(super) fn expected_percentage((least, most): (f64, f64)) -> String {
    format!("a number from {least} to {most} with `{MARK_OF_A_PERCENTAGE}` after it")
}

pub(super) fn percentage_between(text: &str, range: (f64, f64)) -> Option<Data> {
    number_between(text.strip_suffix(MARK_OF_A_PERCENTAGE)?, range)
}

pub(super) fn number_between(text: &str, (least, most): (f64, f64)) -> Option<Data> {
    match number_in(text) {
        ReadNumber::Is { data, size } if (least..=most).contains(&size) => Some(data),
        ReadNumber::Is { .. } | ReadNumber::DoesNotFit | ReadNumber::IsNone => None,
    }
}
