use hanji_lisp::Data;

use crate::complaint::found;

#[must_use]
pub fn length_in(data: &Data) -> Option<f32> {
    match data {
        Data::Integer(integer) => integer.to_string().parse().ok(),
        Data::Decimal(decimal) => decimal.to_string().parse().ok(),
        Data::Boolean(_)
        | Data::Symbol(_)
        | Data::Text(_)
        | Data::List(_)
        | Data::Table(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => None,
    }
}

#[must_use]
pub fn digits_of(number: &Data) -> String {
    match number {
        Data::Integer(integer) => integer.to_string(),
        Data::Decimal(decimal) => decimal.to_string(),
        Data::Boolean(_)
        | Data::Symbol(_)
        | Data::Text(_)
        | Data::List(_)
        | Data::Table(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => found(number),
    }
}

#[must_use]
pub fn data_of(length: f32) -> Data {
    let written = length.to_string();
    if let Ok(integer) = written.parse() {
        Data::Integer(integer)
    } else {
        Data::Decimal(written.parse().unwrap_or_default())
    }
}
