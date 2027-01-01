use hanji_lisp::Data;

use crate::layers::Layers;
use crate::letters::holds_as_typed;
use crate::view::{table, word};

const TEXT_THAT_FINDS_NOTHING: &str = "zzz";
const CHARACTERS_OF_A_LONG_TITLE: usize = 80;
const MANY_COMMANDS: usize = 64;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ListedCommand {
    pub name: String,
    pub title: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CommandPalette {
    pub text: String,
    pub commands: Vec<ListedCommand>,
    pub chosen: usize,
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
        table(vec![
            (":text", Data::Text(self.text.clone())),
            (":commands", Data::List(commands.collect())),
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

#[must_use]
pub fn awkward_palettes(layers: &Layers) -> Vec<AwkwardPalette> {
    let many = commands_with_long_titles(layers);
    vec![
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
    ]
}
