use hanji_lisp::Kind;

use crate::complaint::Complaint;
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::words::{check_that_no_quotes_hold, told, wrong_count};
use crate::lines::meaning::{Act, MeantLine, Names, options, tokens};
use crate::lines::reading::{Line, Word};
use crate::names::nearest_to;

const THE_NAME_OF_A_SETTING: &str = "the name of a setting";

fn unknown_setting(name: &Word, names: &Names) -> Box<LeftOut> {
    let options = names.options.iter().map(|(option, _)| option);
    let tokens = names.tokens.iter().map(|(token, _)| token);
    let colors = names.colors.iter().map(|(color, _)| color);
    let known: Vec<String> = options.chain(tokens).chain(colors).cloned().collect();
    let nearest = nearest_to(&name.text, &known);
    let message = format!("no setting has the name {}", told(name));
    let complaint = match &nearest {
        Some(nearest) => Complaint::new(
            Kind::UnknownName,
            format!("{message}; the nearest one is `{nearest}`"),
        )
        .expecting(format!("{THE_NAME_OF_A_SETTING}, such as `{nearest}`")),
        None => Complaint::new(Kind::UnknownName, message).expecting(THE_NAME_OF_A_SETTING),
    };
    LeftOut::at(&name.place, complaint.finding(told(name))).with_the_nearest(nearest)
}

fn act_of(name: &Word, values: &[Word], names: &Names) -> Result<Act, Box<LeftOut>> {
    let is_named = |held: &String| *held == name.text;
    if let Some((held, takes)) = names.options.iter().find(|(held, _)| is_named(held)) {
        return Ok(Act::SetsAnOption {
            name: held.clone(),
            value: options::value_in(name, values, takes)?,
        });
    }
    if let Some((held, takes)) = names.tokens.iter().find(|(held, _)| is_named(held)) {
        return Ok(Act::SetsAToken {
            name: held.clone(),
            value: tokens::value_in(name, values, *takes)?,
        });
    }
    if let Some((held, takes)) = names.colors.iter().find(|(held, _)| is_named(held)) {
        let [light, dark] = tokens::opaque_colors_in(name, values, *takes)?;
        return Ok(Act::SetsAColor {
            name: held.clone(),
            light,
            dark,
        });
    }
    Err(unknown_setting(name, names))
}

pub(super) fn setting_in(line: &Line, names: &Names) -> Result<MeantLine, Box<LeftOut>> {
    let [name, values @ ..] = line.rest.as_slice() else {
        let expected = "the name of a setting and its value";
        return Err(wrong_count(&line.first, (&line.rest, 0), expected));
    };
    check_that_no_quotes_hold(name, THE_NAME_OF_A_SETTING)?;
    Ok(MeantLine {
        act: act_of(name, values, names)?,
        starts_at: line.first.place.clone(),
        named_at: name.place.clone(),
    })
}
