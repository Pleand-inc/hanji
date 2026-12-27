use hanji_lisp::Kind;

use crate::color::color_written;
use crate::complaint::Complaint;
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::words::{
    check_that_no_quotes_hold, only_word_without_quotes, told, wrong_count, wrong_value,
};
use crate::lines::meaning::{TakenByAToken, ValueOfAToken};
use crate::lines::number::number_between;
use crate::lines::reading::Word;
use crate::pipe::shape::Color;
use crate::terminal::colors::Rgb;

const ONE_COLOR_OR_TWO: &str = "one colour for both appearances, or a light one and a dark one";
const A_COLOR: &str = "a colour of the form `#rrggbb` or `#rrggbbaa` in hexadecimal digits";
const MARK_OF_A_PERCENTAGE: char = '%';

fn light_and_dark(name: &Word, values: &[Word]) -> Result<[Word; 2], Box<LeftOut>> {
    match values {
        [both] => Ok([both.clone(), both.clone()]),
        [light, dark] => Ok([light.clone(), dark.clone()]),
        [] | [_, _, _, ..] => Err(wrong_count(name, (values, 2), ONE_COLOR_OR_TWO)),
    }
}

fn color_at(name: &Word, value: &Word) -> Result<Color, Box<LeftOut>> {
    check_that_no_quotes_hold(value, A_COLOR)?;
    color_written(&value.text).ok_or_else(|| wrong_value(name, value, A_COLOR))
}

fn opaque_color_at(name: &Word, value: &Word) -> Result<Rgb, Box<LeftOut>> {
    let color = color_at(name, value)?;
    if color.alpha == u8::MAX {
        return Ok(Rgb::new(color.red, color.green, color.blue));
    }
    Err(LeftOut::at(
        &value.place,
        Complaint::new(
            Kind::Value,
            "the colours of a terminal are opaque, and `opacity` alone lets the desktop through",
        )
        .expecting("a colour without the last two digits, and `opacity` on a line of its own")
        .finding(told(value)),
    ))
}

pub(super) fn opaque_colors_in(name: &Word, values: &[Word]) -> Result<[Rgb; 2], Box<LeftOut>> {
    let [light, dark] = light_and_dark(name, values)?;
    Ok([
        opaque_color_at(name, &light)?,
        opaque_color_at(name, &dark)?,
    ])
}

pub(super) fn value_in(
    name: &Word,
    values: &[Word],
    takes: TakenByAToken,
) -> Result<ValueOfAToken, Box<LeftOut>> {
    match takes {
        TakenByAToken::Color => {
            let [light, dark] = light_and_dark(name, values)?;
            color_at(name, &light)?;
            color_at(name, &dark)?;
            Ok(ValueOfAToken::Colors {
                light: light.text,
                dark: dark.text,
            })
        }
        TakenByAToken::Number { least, most } => {
            let expected =
                format!("a number from {least} to {most} without `{MARK_OF_A_PERCENTAGE}`");
            let value = only_word_without_quotes(name, values, &expected)?;
            number_between(&value.text, (least, most))
                .map(ValueOfAToken::Number)
                .ok_or_else(|| wrong_value(name, &value, &expected))
        }
        TakenByAToken::Percentage { least, most } => {
            let expected =
                format!("a number from {least} to {most} with `{MARK_OF_A_PERCENTAGE}` after it");
            let value = only_word_without_quotes(name, values, &expected)?;
            value
                .text
                .strip_suffix(MARK_OF_A_PERCENTAGE)
                .and_then(|number| number_between(number, (least, most)))
                .map(ValueOfAToken::Percentage)
                .ok_or_else(|| wrong_value(name, &value, &expected))
        }
    }
}
