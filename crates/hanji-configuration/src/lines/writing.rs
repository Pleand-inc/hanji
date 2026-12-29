use hanji_lisp::{Data, Language};

use crate::complaint::found;
use crate::definitions::{Binding, Does};
use crate::drawing::Fault;
use crate::keys::Reach;
use crate::lines::colors::ColorOfTheTerminals;
use crate::lines::meaning::{Names, OFF, ON, TakenByAnOption, ValueOfAToken};
use crate::lines::number::{MARK_OF_A_PERCENTAGE, ReadNumber, number_in};
use crate::loaded::layers_of;
use crate::numbers::digits_of;
use crate::settings::{text_of_a_color, value_of};
use crate::shipped::Shipped;
use crate::terminal::colors::Appearances;
use crate::tokens::Tokens;

const LETTERS_THAT_NEED_QUOTES: [char; 3] = [' ', '\t', '"'];

fn written_text(text: &str) -> String {
    let is_another_word = text == OFF || number_in(text) != ReadNumber::IsNone;
    if text.is_empty() || is_another_word || text.contains(LETTERS_THAT_NEED_QUOTES) {
        let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    } else {
        text.to_owned()
    }
}

fn written(data: &Data) -> String {
    match data {
        Data::Boolean(true) => ON.to_owned(),
        Data::Boolean(false) => OFF.to_owned(),
        Data::Integer(_) | Data::Decimal(_) => digits_of(data),
        Data::Symbol(word) => word.strip_prefix(':').unwrap_or(word).to_owned(),
        Data::Text(text) => written_text(text),
        Data::List(items) => items.iter().map(written).collect::<Vec<_>>().join(" "),
        Data::Table(_)
        | Data::Object(_)
        | Data::Function(_)
        | Data::Refusal(_)
        | Data::Other(_) => found(data),
    }
}

fn one_color_or_two([light, dark]: [String; 2]) -> String {
    if light == dark {
        light
    } else {
        format!("{light} {dark}")
    }
}

fn written_percentage(number: &Data) -> String {
    format!("{}{MARK_OF_A_PERCENTAGE}", digits_of(number))
}

fn written_option(value: &Data, taken: &TakenByAnOption) -> String {
    match taken {
        TakenByAnOption::Percentage { .. } => written_percentage(value),
        TakenByAnOption::Folder
        | TakenByAnOption::Command
        | TakenByAnOption::CommandOrOff
        | TakenByAnOption::Texts
        | TakenByAnOption::Switch
        | TakenByAnOption::Number { .. }
        | TakenByAnOption::OneOf(_)
        | TakenByAnOption::RelayOrOff => written(value),
    }
}

fn written_token(value: ValueOfAToken) -> String {
    match value {
        ValueOfAToken::Colors { light, dark } => one_color_or_two([light, dark]),
        ValueOfAToken::Number(number) => digits_of(&number),
        ValueOfAToken::Percentage(number) => written_percentage(&number),
    }
}

fn written_color(color: ColorOfTheTerminals, appearances: &Appearances) -> String {
    let in_each = [&appearances.light, &appearances.dark].map(|colors| color.color_in(colors));
    one_color_or_two(in_each.map(|color| color.map_or_else(|| OFF.to_owned(), text_of_a_color)))
}

fn line_of_the_key(binding: &Binding) -> String {
    let key = match &binding.reach {
        Reach::ItsWindows => binding.key.to_string(),
        Reach::EveryApp { written } => written.clone(),
    };
    match &binding.does {
        Does::Runs { order, .. } => {
            let arguments = order.arguments.iter().map(written);
            let words: Vec<String> = [order.command.clone()]
                .into_iter()
                .chain(arguments)
                .collect();
            format!("bind {key} {}", words.join(" "))
        }
        Does::Nothing => format!("unbind {key}"),
    }
}

pub fn lines_of_the_default(
    (language, shipped): (&Language, &Shipped),
) -> Result<Vec<String>, Vec<Fault>> {
    let layers = layers_of(None, (language, shipped), &mut Vec::new())?;
    let holds_nothing = |value: &Data| *value == Data::List(Vec::new());
    let options = Names::of(shipped)
        .options
        .into_iter()
        .filter_map(|(name, taken)| {
            let value = value_of(&format!(":{name}"), &layers.options);
            (!holds_nothing(&value)).then(|| (name, written_option(&value, &taken)))
        });
    let tokens = Tokens::of(shipped).map_or_default(|tokens| tokens.values());
    let tokens = tokens
        .into_iter()
        .map(|(name, value)| (name, written_token(value)));
    let appearances = layers.options.description().appearances;
    let colors = ColorOfTheTerminals::all().into_iter();
    let colors = colors.map(|color| (color.name(), written_color(color, &appearances)));
    let settings = options
        .chain(tokens)
        .chain(colors)
        .map(|(name, value)| format!("set {name} {value}"));
    let keys = layers.default.definitions.bindings.iter();
    Ok(settings.chain(keys.map(line_of_the_key)).collect())
}
