use hanji_lisp::Takes;

use crate::lines::colors::ColorOfTheTerminals;
use crate::lines::meaning::{Names, TakenByAnOption};
use crate::offers::properties_of_the_options;
use crate::shipped::Shipped;
use crate::tokens::Tokens;

fn without_the_colon(word: &str) -> String {
    word.strip_prefix(':').unwrap_or(word).to_owned()
}

fn taken_by((option, takes): &(&str, Takes)) -> Option<TakenByAnOption> {
    match takes {
        Takes::Boolean => Some(TakenByAnOption::Switch),
        Takes::Texts => Some(TakenByAnOption::Texts),
        Takes::Number { least, most } => {
            let (least, most) = (*least, *most);
            Some(if *option == ":quick-terminal-size" {
                TakenByAnOption::Percentage { least, most }
            } else {
                TakenByAnOption::Number { least, most }
            })
        }
        Takes::OneOf(words) => {
            let words = words.iter().map(|word| without_the_colon(word));
            Some(TakenByAnOption::OneOf(words.collect()))
        }
        Takes::Anything => match *option {
            ":new-tab-folder" => Some(TakenByAnOption::Folder),
            ":new-tab-command" => Some(TakenByAnOption::Command),
            ":new-tab-resume-command" => Some(TakenByAnOption::CommandOrOff),
            ":relay" => Some(TakenByAnOption::RelayOrOff),
            _ => None,
        },
        Takes::Data { .. }
        | Takes::Integer { .. }
        | Takes::Text { .. }
        | Takes::Symbol
        | Takes::Table
        | Takes::Function
        | Takes::Object(_) => None,
    }
}

impl Names {
    #[must_use]
    pub fn of(shipped: &Shipped) -> Self {
        let options = properties_of_the_options();
        let options = options
            .iter()
            .filter_map(|option| Some((without_the_colon(option.0), taken_by(option)?)));
        let colors = ColorOfTheTerminals::all().into_iter();
        Self {
            options: options.collect(),
            tokens: Tokens::of(shipped).map_or_default(|tokens| tokens.taken()),
            colors: colors.map(|color| (color.name(), color.taken())).collect(),
        }
    }
}
