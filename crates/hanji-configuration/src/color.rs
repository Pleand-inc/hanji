use hanji_lisp::{Data, Kind};

use crate::complaint::{Complaint, found};
use crate::pipe::shape::Color;
use crate::terminal::colors::Rgb;

const FORMS: &str = "a string of the form \"#rrggbb\" or \"#rrggbbaa\" in hexadecimal digits";
const HEXADECIMAL: u32 = 16;

#[must_use]
pub fn color_written(text: &str) -> Option<Color> {
    let digits = text.strip_prefix('#')?;
    if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let with_opacity = match digits.len() {
        6 => format!("{digits}ff"),
        8 => digits.to_owned(),
        _ => return None,
    };
    let [red, green, blue, alpha] = u32::from_str_radix(&with_opacity, HEXADECIMAL)
        .ok()?
        .to_be_bytes();
    Some(Color {
        red,
        green,
        blue,
        alpha,
    })
}

fn color_expecting(expected: &str, data: &Data) -> Result<Color, Complaint> {
    let Data::Text(text) = data else {
        return Err(Complaint::new(Kind::Type, "a colour is a string")
            .expecting(expected)
            .finding(found(data)));
    };
    color_written(text).ok_or_else(|| {
        Complaint::new(Kind::Value, "the string is no colour")
            .expecting(expected)
            .finding(found(data))
    })
}

pub fn color_in(data: &Data) -> Result<Color, Complaint> {
    color_expecting(FORMS, data)
}

pub fn opaque_color_in(data: &Data) -> Result<Rgb, Complaint> {
    opaque(color_in(data)?, data)
}

pub fn opaque_color_or_none_in(data: &Data) -> Result<Option<Rgb>, Complaint> {
    if *data == Data::Boolean(false) {
        return Ok(None);
    }
    let color = color_expecting(&format!("{FORMS}, or #f for no colour"), data)?;
    opaque(color, data).map(Some)
}

fn opaque(color: Color, data: &Data) -> Result<Rgb, Complaint> {
    if color.alpha == u8::MAX {
        return Ok(Rgb::new(color.red, color.green, color.blue));
    }
    Err(Complaint::new(
        Kind::Value,
        "the colours of a terminal are opaque, and `:opacity` alone lets the desktop through",
    )
    .expecting("a colour without the last two digits, and `:opacity` beside the colours")
    .finding(found(data)))
}
