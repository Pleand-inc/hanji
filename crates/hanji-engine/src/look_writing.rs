use std::fmt;

use crate::look::{Attribute, Color, Look, Underline};

const VALUES_OF_THE_ATTRIBUTES: [(Attribute, u8); 8] = [
    (Attribute::Bold, 1),
    (Attribute::Faint, 2),
    (Attribute::Italic, 3),
    (Attribute::Blinking, 5),
    (Attribute::Reversed, 7),
    (Attribute::Hidden, 8),
    (Attribute::StruckOut, 9),
    (Attribute::Overlined, 53),
];
const TEXT: u8 = 38;
const BACKGROUND: u8 = 48;
const UNDERLINE: u8 = 58;

pub fn write_the_values_of(look: Look, out: &mut fmt::Formatter<'_>) -> fmt::Result {
    out.write_str("0")?;
    for (attribute, value) in VALUES_OF_THE_ATTRIBUTES {
        if look.has(attribute) {
            write!(out, ";{value}")?;
        }
    }
    out.write_str(match look.underline {
        Underline::None => "",
        Underline::Straight => ";4",
        Underline::Double => ";4:2",
        Underline::Curly => ";4:3",
        Underline::Dotted => ";4:4",
        Underline::Dashed => ";4:5",
    })?;
    let painted = [
        (TEXT, look.text),
        (BACKGROUND, look.background),
        (UNDERLINE, look.color_of_the_underline),
    ];
    for (kind, color) in painted {
        if let Some(value) = value_of_the_16(kind, color) {
            write!(out, ";{value}")?;
        }
    }
    for (kind, color) in painted {
        if let Color::OfThePalette(number) = color
            && value_of_the_16(kind, color).is_none()
        {
            write!(out, ";{kind}:5:{number}")?;
        }
    }
    for (kind, color) in painted {
        if let Color::Direct { red, green, blue } = color {
            write!(out, ";{kind}:2::{red}:{green}:{blue}")?;
        }
    }
    Ok(())
}

fn value_of_the_16(kind: u8, color: Color) -> Option<u8> {
    let Color::OfThePalette(number) = color else {
        return None;
    };
    let (first, first_bright) = match kind {
        TEXT => (30, 90),
        BACKGROUND => (40, 100),
        _ => return None,
    };
    match number {
        0..=7 => Some(first + number),
        8..=15 => Some(first_bright + number - 8),
        _ => None,
    }
}
