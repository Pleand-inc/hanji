use hanji_lisp::Data;

use crate::layers::Layers;
use crate::letters::holds_as_typed;
use crate::loading::list_of;
use crate::request::Notice;
use crate::sentences;
use crate::view::{table, word};

const TEXT_THAT_FINDS_NOTHING: &str = "zzz";
const CHARACTERS_OF_A_LONG_TITLE: usize = 80;
const MANY_COMMANDS: usize = 64;
const AN_EXPRESSION: &str = "(+ 1 2)";
const MANY_LINES: usize = 130;
const COLUMNS_OF_A_FULL_LINE: usize = 56;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ListedCommand {
    pub name: String,
    pub title: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AnswerInThePalette {
    pub sentence: Option<String>,
    pub lines: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CommandPalette {
    pub text: String,
    pub commands: Vec<ListedCommand>,
    pub chosen: usize,
    pub answer: Option<AnswerInThePalette>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum PaletteOfTheWindow {
    #[default]
    Closed,
    CannotOpen,
    Open(CommandPalette),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AwkwardPalette {
    pub name: &'static str,
    pub palette: CommandPalette,
}

#[must_use]
pub fn is_an_expression(text: &str) -> bool {
    text.trim_start().starts_with('(')
}

impl AnswerInThePalette {
    #[must_use]
    pub fn of_the_result(result: &Data, notice: Option<&Notice>) -> Self {
        if let Data::Refusal(reason) = result {
            let told = notice.and_then(Notice::text).map(str::to_owned);
            let sentence = told.unwrap_or_else(|| sentences::of_a_refusal_without_a_notice(reason));
            return Self {
                sentence: Some(sentence),
                lines: Vec::new(),
            };
        }
        let value = if let Data::Text(written) = result {
            Some(written.clone())
        } else {
            None
        };
        Self {
            sentence: None,
            lines: value.into_iter().collect(),
        }
    }

    fn data(&self) -> Data {
        let sentence = self.sentence.clone();
        table(vec![
            (
                ":sentence",
                sentence.map_or(Data::Boolean(false), Data::Text),
            ),
            (":lines", list_of(&self.lines)),
        ])
    }
}

impl ListedCommand {
    #[must_use]
    pub fn is_found_by(&self, text: &str) -> bool {
        holds_as_typed(&self.title, text) || holds_as_typed(&self.name, text)
    }

    fn data(&self, is_chosen: bool) -> Data {
        table(vec![
            (":name", word(&self.name)),
            (":title", Data::Text(self.title.clone())),
            (":chosen", Data::Boolean(is_chosen)),
        ])
    }
}

impl PaletteOfTheWindow {
    #[must_use]
    pub fn open(&self) -> Option<&CommandPalette> {
        match self {
            Self::Open(palette) => Some(palette),
            Self::Closed | Self::CannotOpen => None,
        }
    }
}

impl CommandPalette {
    #[must_use]
    pub fn of(layers: &Layers) -> Self {
        Self {
            commands: layers.commands_to_find(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn data(&self) -> Data {
        let commands = self.commands.iter().enumerate();
        let commands = commands.map(|(place, command)| command.data(place == self.chosen));
        let answer = self.answer.as_ref();
        table(vec![
            (":text", Data::Text(self.text.clone())),
            (":commands", Data::List(commands.collect())),
            (":expression", Data::Boolean(is_an_expression(&self.text))),
            (
                ":answer",
                answer.map_or(Data::Boolean(false), AnswerInThePalette::data),
            ),
        ])
    }
}

fn commands_with_long_titles(layers: &Layers) -> Vec<ListedCommand> {
    let commands = layers.commands_to_find();
    commands
        .iter()
        .cycle()
        .take(MANY_COMMANDS)
        .map(|command| ListedCommand {
            name: command.name.clone(),
            title: "가".repeat(CHARACTERS_OF_A_LONG_TITLE),
        })
        .collect()
}

fn awkward_answers() -> [(&'static str, Option<AnswerInThePalette>); 5] {
    let value = |lines| AnswerInThePalette {
        sentence: None,
        lines,
    };
    let told = |sentence: &str, lines: &[&str]| AnswerInThePalette {
        sentence: Some(sentence.to_owned()),
        lines: lines.iter().map(|line| (*line).to_owned()).collect(),
    };
    [
        ("an expression without an answer", None),
        (
            "an expression and a value of one line",
            Some(value(vec!["3".to_owned()])),
        ),
        (
            "an expression and a value of 130 lines",
            Some(value(vec!["1".repeat(COLUMNS_OF_A_FULL_LINE); MANY_LINES])),
        ),
        (
            "an expression and an error with three lines",
            Some(told(
                "1번째 글자: 값의 종류가 맞지 않아요",
                &[
                    "the first argument has another kind than expected",
                    "expected a list",
                    "found the integer 3",
                ],
            )),
        ),
        (
            "an expression and a refusal",
            Some(told("명령이 거절됐어요: disconnected", &[])),
        ),
    ]
}

#[must_use]
pub fn awkward_palettes(layers: &Layers) -> Vec<AwkwardPalette> {
    let many = commands_with_long_titles(layers);
    let of_an_expression = awkward_answers().map(|(name, answer)| AwkwardPalette {
        name,
        palette: CommandPalette {
            text: AN_EXPRESSION.to_owned(),
            answer,
            ..CommandPalette::default()
        },
    });
    let of_commands = [
        AwkwardPalette {
            name: "the text `zzz` and no command",
            palette: CommandPalette {
                text: TEXT_THAT_FINDS_NOTHING.to_owned(),
                ..CommandPalette::default()
            },
        },
        AwkwardPalette {
            name: "one command, which is chosen",
            palette: CommandPalette {
                commands: many.iter().take(1).cloned().collect(),
                ..CommandPalette::default()
            },
        },
        AwkwardPalette {
            name: "64 commands with titles of 80 characters, of which the last is chosen",
            palette: CommandPalette {
                chosen: many.len().saturating_sub(1),
                commands: many,
                ..CommandPalette::default()
            },
        },
    ];
    of_commands.into_iter().chain(of_an_expression).collect()
}
