use crate::look::{Attribute, Color, Look, Underline};
use crate::reader::Parameter;

const KIND_OF_A_DIRECT_COLOR: u16 = 2;
const KIND_OF_A_COLOR_OF_THE_PALETTE: u16 = 5;
const VALUES_OF_A_DIRECT_COLOR: usize = 4;
const VALUES_OF_A_COLOR_OF_THE_PALETTE: usize = 2;
const FIRST_BRIGHT_COLOR: u16 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Painted {
    Text,
    Background,
    Underline,
}

pub fn look_after(look: Look, parameters: &[Parameter]) -> Look {
    if parameters.is_empty() {
        return Look::default();
    }
    let mut look = look;
    let mut rest = parameters;
    while let Some((first, others)) = rest.split_first() {
        let parts = others
            .iter()
            .take_while(|parameter| parameter.after_a_colon)
            .count();
        let taken = if parts == 0 {
            take_a_value_alone(&mut look, first.value, others)
        } else {
            let parts_of_the_value = others.get(..parts).unwrap_or_default();
            take_a_value_with_parts(&mut look, first.value, parts_of_the_value);
            parts
        };
        rest = others.get(taken..).unwrap_or_default();
    }
    look
}

fn take_a_value_alone(look: &mut Look, value: u16, others: &[Parameter]) -> usize {
    let Some(painted) = painted_by(value) else {
        *look = look_after_a_value(*look, value);
        return 0;
    };
    let (color, taken) = color_after_semicolons(others);
    if let Some(color) = color {
        *look = painted_with(*look, painted, color);
    }
    taken
}

fn take_a_value_with_parts(look: &mut Look, value: u16, parts: &[Parameter]) {
    if let Some(painted) = painted_by(value) {
        if let Some(color) = color_after_colons(parts) {
            *look = painted_with(*look, painted, color);
        }
    } else if let (4, [style]) = (value, parts) {
        look.underline = underline_of(style.value).unwrap_or(look.underline);
    }
}

fn painted_by(value: u16) -> Option<Painted> {
    match value {
        38 => Some(Painted::Text),
        48 => Some(Painted::Background),
        58 => Some(Painted::Underline),
        _ => None,
    }
}

fn painted_with(mut look: Look, painted: Painted, color: Color) -> Look {
    match painted {
        Painted::Text => look.text = color,
        Painted::Background => look.background = color,
        Painted::Underline => look.color_of_the_underline = color,
    }
    look
}

fn color_after_semicolons(others: &[Parameter]) -> (Option<Color>, usize) {
    match others.first().map(|kind| kind.value) {
        Some(KIND_OF_A_DIRECT_COLOR) => (
            others
                .get(1..VALUES_OF_A_DIRECT_COLOR)
                .and_then(direct_color),
            VALUES_OF_A_DIRECT_COLOR,
        ),
        Some(KIND_OF_A_COLOR_OF_THE_PALETTE) => (
            others.get(1).copied().and_then(color_of_the_palette),
            VALUES_OF_A_COLOR_OF_THE_PALETTE,
        ),
        Some(_) => (None, 1),
        None => (None, 0),
    }
}

fn color_after_colons(parts: &[Parameter]) -> Option<Color> {
    let (kind, values) = parts.split_first()?;
    match (kind.value, values) {
        (KIND_OF_A_COLOR_OF_THE_PALETTE, [number]) => color_of_the_palette(*number),
        (KIND_OF_A_DIRECT_COLOR, [_, _, _]) => direct_color(values),
        (KIND_OF_A_DIRECT_COLOR, [_, colors @ ..]) => direct_color(colors),
        _ => None,
    }
}

fn color_of_the_palette(number: Parameter) -> Option<Color> {
    u8::try_from(number.value).ok().map(Color::OfThePalette)
}

fn direct_color(values: &[Parameter]) -> Option<Color> {
    let [red, green, blue] = values else {
        return None;
    };
    Some(Color::Direct {
        red: u8::try_from(red.value).ok()?,
        green: u8::try_from(green.value).ok()?,
        blue: u8::try_from(blue.value).ok()?,
    })
}

fn color_of_the_16(number: u16) -> Color {
    u8::try_from(number).map_or(Color::Default, Color::OfThePalette)
}

fn underline_of(style: u16) -> Option<Underline> {
    match style {
        0 => Some(Underline::None),
        1 => Some(Underline::Straight),
        2 => Some(Underline::Double),
        3 => Some(Underline::Curly),
        4 => Some(Underline::Dotted),
        5 => Some(Underline::Dashed),
        _ => None,
    }
}

fn look_after_a_value(look: Look, value: u16) -> Look {
    match value {
        0 => Look::default(),
        1 => look.with(Attribute::Bold),
        2 => look.with(Attribute::Faint),
        3 => look.with(Attribute::Italic),
        4 => with_the_underline(look, Underline::Straight),
        5 | 6 => look.with(Attribute::Blinking),
        7 => look.with(Attribute::Reversed),
        8 => look.with(Attribute::Hidden),
        9 => look.with(Attribute::StruckOut),
        21 => with_the_underline(look, Underline::Double),
        22 => look.without(Attribute::Bold).without(Attribute::Faint),
        23 => look.without(Attribute::Italic),
        24 => with_the_underline(look, Underline::None),
        25 => look.without(Attribute::Blinking),
        27 => look.without(Attribute::Reversed),
        28 => look.without(Attribute::Hidden),
        29 => look.without(Attribute::StruckOut),
        53 => look.with(Attribute::Overlined),
        55 => look.without(Attribute::Overlined),
        _ => look_after_a_color(look, value),
    }
}

fn with_the_underline(mut look: Look, underline: Underline) -> Look {
    look.underline = underline;
    look
}

fn look_after_a_color(look: Look, value: u16) -> Look {
    match value {
        30..=37 => painted_with(look, Painted::Text, color_of_the_16(value - 30)),
        39 => painted_with(look, Painted::Text, Color::Default),
        90..=97 => painted_with(look, Painted::Text, bright_color(value - 90)),
        40..=47 => painted_with(look, Painted::Background, color_of_the_16(value - 40)),
        49 => painted_with(look, Painted::Background, Color::Default),
        100..=107 => painted_with(look, Painted::Background, bright_color(value - 100)),
        59 => painted_with(look, Painted::Underline, Color::Default),
        _ => look,
    }
}

fn bright_color(number: u16) -> Color {
    color_of_the_16(number + FIRST_BRIGHT_COLOR)
}
