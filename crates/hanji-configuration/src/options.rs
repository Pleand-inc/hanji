use hanji_lisp::{Argument, Data, Kind, Written};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::tabs::{Command, MOST_ARGUMENTS_OF_A_COMMAND};

use crate::color::{opaque_color_in, opaque_color_or_none_in};
use crate::complaint::{Complaint, found};
use crate::description::CursorOptions;
use crate::description::CursorShape;
use crate::description::Description;
use crate::description::FontOptions;
use crate::folders::{FORMS_OF_A_FOLDER, is_a_folder};
use crate::numbers::length_in;
use crate::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};
use crate::relay::{NamedRelay, relay_in};
use crate::terminal::colors::{Appearances, Colors, Rgb};

pub(super) const COLORS_OF_A_PALETTE: usize = 16;
const ENTRIES_OF_THE_COLORS: &str = ":foreground, :bold, :background, :cursor, :cursor-text, \
                                     :selection, :selection-text and :palette";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StartAgents {
    WhenShown,
    AtOnce,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionKey {
    Alt,
    Characters,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ResumeCommand {
    None,
    Is(Command),
}

impl ResumeCommand {
    #[must_use]
    pub fn command(&self) -> Option<Command> {
        match self {
            Self::None => None,
            Self::Is(command) => Some(command.clone()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ColorOrNone {
    None,
    Is(Rgb),
}

impl From<Option<Rgb>> for ColorOrNone {
    fn from(color: Option<Rgb>) -> Self {
        color.map_or(Self::None, Self::Is)
    }
}

impl ColorOrNone {
    fn color(self) -> Option<Rgb> {
        match self {
            Self::None => None,
            Self::Is(color) => Some(color),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TerminalColors {
    foreground: Option<Rgb>,
    bold: Option<ColorOrNone>,
    background: Option<Rgb>,
    cursor: Option<Rgb>,
    cursor_text: Option<ColorOrNone>,
    selection: Option<Rgb>,
    selection_text: Option<ColorOrNone>,
    palette: Option<[Rgb; COLORS_OF_A_PALETTE]>,
}

impl From<Colors> for TerminalColors {
    fn from(colors: Colors) -> Self {
        Self {
            foreground: Some(colors.text),
            bold: Some(colors.bold.into()),
            background: Some(colors.background),
            cursor: Some(colors.cursor),
            cursor_text: Some(colors.cursor_text.into()),
            selection: Some(colors.selection),
            selection_text: Some(colors.selection_text.into()),
            palette: Some(colors.named),
        }
    }
}

impl TerminalColors {
    fn in_a_table(data: &Data, items: &[Written]) -> Result<Self, Complaint> {
        let Data::Table(entries) = data else {
            return Err(Complaint::new(Kind::Type, "the colours are no table")
                .expecting(format!("a table with any of {ENTRIES_OF_THE_COLORS}"))
                .finding(found(data)));
        };
        let mut colors = Self::default();
        for (place, (name, value)) in entries.iter().enumerate() {
            let written = items.get(place);
            match name.as_str() {
                ":foreground" => colors.foreground = Some(color_written_at(written, value)?),
                ":bold" => colors.bold = Some(color_or_none_written_at(written, value)?),
                ":background" => colors.background = Some(color_written_at(written, value)?),
                ":cursor" => colors.cursor = Some(color_written_at(written, value)?),
                ":cursor-text" => {
                    colors.cursor_text = Some(color_or_none_written_at(written, value)?);
                }
                ":selection" => colors.selection = Some(color_written_at(written, value)?),
                ":selection-text" => {
                    colors.selection_text = Some(color_or_none_written_at(written, value)?);
                }
                ":palette" => colors.palette = Some(palette_written_at(written, value)?),
                _ => {
                    return Err(Complaint::new(
                        Kind::Value,
                        format!("the colours of a terminal have no `{name}`"),
                    )
                    .expecting(format!("any of {ENTRIES_OF_THE_COLORS}"))
                    .finding(format!("`{name}`")));
                }
            }
        }
        Ok(colors)
    }

    fn on(self, below: &Self) -> Self {
        Self {
            foreground: self.foreground.or(below.foreground),
            bold: self.bold.or(below.bold),
            background: self.background.or(below.background),
            cursor: self.cursor.or(below.cursor),
            cursor_text: self.cursor_text.or(below.cursor_text),
            selection: self.selection.or(below.selection),
            selection_text: self.selection_text.or(below.selection_text),
            palette: self.palette.or(below.palette),
        }
    }

    fn over(&self, colors: Colors) -> Colors {
        Colors {
            text: self.foreground.unwrap_or(colors.text),
            bold: self.bold.map_or(colors.bold, ColorOrNone::color),
            background: self.background.unwrap_or(colors.background),
            cursor: self.cursor.unwrap_or(colors.cursor),
            cursor_text: self
                .cursor_text
                .map_or(colors.cursor_text, ColorOrNone::color),
            selection: self.selection.unwrap_or(colors.selection),
            selection_text: self
                .selection_text
                .map_or(colors.selection_text, ColorOrNone::color),
            named: self.palette.unwrap_or(colors.named),
        }
    }
}

fn at_its_value(written: Option<&Written>, complaint: Complaint) -> Complaint {
    match written {
        Some(written) => complaint.at(written.span),
        None => complaint,
    }
}

fn color_written_at(written: Option<&Written>, data: &Data) -> Result<Rgb, Complaint> {
    opaque_color_in(data).map_err(|complaint| at_its_value(written, complaint))
}

fn color_or_none_written_at(
    written: Option<&Written>,
    data: &Data,
) -> Result<ColorOrNone, Complaint> {
    opaque_color_or_none_in(data)
        .map(ColorOrNone::from)
        .map_err(|complaint| at_its_value(written, complaint))
}

fn palette_written_at(
    written: Option<&Written>,
    data: &Data,
) -> Result<[Rgb; COLORS_OF_A_PALETTE], Complaint> {
    let expected = format!("a list of {COLORS_OF_A_PALETTE} colours");
    let Data::List(items) = data else {
        return Err(Complaint::new(Kind::Type, "`:palette` is no list")
            .expecting(expected)
            .finding(found(data)));
    };
    let colors = items
        .iter()
        .enumerate()
        .map(|(place, color)| {
            let its_own = written.and_then(|palette| palette.items.get(place));
            color_written_at(its_own.or(written), color)
        })
        .collect::<Result<Vec<_>, _>>()?;
    <[Rgb; COLORS_OF_A_PALETTE]>::try_from(colors).map_err(|colors| {
        Complaint::new(Kind::Value, "`:palette` has another count of colours")
            .expecting(expected)
            .finding(format!("a list of {}", colors.len()))
    })
}

pub fn command_in(data: &Data) -> Result<Command, Complaint> {
    let expected = "a list of strings with the program and its arguments";
    let wrong =
        |kind: Kind| Complaint::new(kind, "a command is a list of strings").finding(found(data));
    let Data::List(items) = data else {
        let complaint = wrong(Kind::Type);
        return Err(match data {
            Data::Text(text) => {
                let words: Vec<String> = text
                    .split_whitespace()
                    .map(|word| format!("{word:?}"))
                    .collect();
                complaint.expecting(format!("{expected}: `'({})`", words.join(" ")))
            }
            Data::Function(_) => complaint.expecting(format!(
                "{expected}; the commands of Claude Code are the results of the calls \
                 `(claude-command)` and `(claude-resume-command)`"
            )),
            Data::Boolean(_)
            | Data::Integer(_)
            | Data::Decimal(_)
            | Data::Symbol(_)
            | Data::List(_)
            | Data::Table(_)
            | Data::Object(_)
            | Data::Refusal(_)
            | Data::Other(_) => complaint.expecting(expected),
        });
    };
    let mut words = Vec::new();
    for item in items {
        let Data::Text(word) = item else {
            return Err(wrong(Kind::Type)
                .expecting(expected)
                .finding(format!("a list that holds {}", found(item))));
        };
        words.push(word.clone());
    }
    let mut words = words.into_iter();
    let program = words.next().ok_or_else(|| {
        wrong(Kind::Value)
            .expecting(expected)
            .finding("an empty list")
    })?;
    let arguments: Vec<String> = words.collect();
    if arguments.len() > MOST_ARGUMENTS_OF_A_COMMAND {
        return Err(
            Complaint::new(Kind::Value, "a command has too many arguments")
                .expecting("a program and at most 1,024 arguments")
                .finding(format!("a program and {} arguments", arguments.len())),
        );
    }
    Ok(Command { program, arguments })
}

pub fn resume_command_in(data: &Data) -> Result<ResumeCommand, Complaint> {
    if *data == Data::Boolean(false) {
        Ok(ResumeCommand::None)
    } else {
        command_in(data).map(ResumeCommand::Is)
    }
}

pub fn folder_in(data: &Data) -> Result<String, Complaint> {
    let folder = if let Data::Text(folder) = data {
        Some(folder).filter(|path| is_a_folder(path))
    } else {
        None
    };
    folder.cloned().ok_or_else(|| {
        Complaint::new(Kind::Value, "the folder of a new tab is no path")
            .expecting(FORMS_OF_A_FOLDER)
            .finding(found(data))
    })
}

fn texts_in(data: &Data) -> Vec<String> {
    let Data::List(items) = data else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            if let Data::Text(text) = item {
                Some(text.clone())
            } else {
                None
            }
        })
        .collect()
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Options {
    pub new_tab_folder: Option<String>,
    pub new_tab_command: Option<Command>,
    pub new_tab_resume_command: Option<ResumeCommand>,
    pub start_agents: Option<StartAgents>,
    pub start_maximised: Option<bool>,
    pub notifications: Option<bool>,
    pub font_families: Option<Vec<String>>,
    pub font_size: Option<f32>,
    pub window_padding_x: Option<f32>,
    pub bright_bold: Option<bool>,
    pub light_colors: TerminalColors,
    pub dark_colors: TerminalColors,
    pub opacity: Option<f32>,
    pub cursor_shape: Option<CursorShape>,
    pub cursor_blinks: Option<bool>,
    pub copies_on_select: Option<bool>,
    pub option_key: Option<OptionKey>,
    pub quick_terminal_position: Option<Edge>,
    pub quick_terminal_size: Option<f32>,
    pub quick_terminal_autohide: Option<bool>,
    pub relay: Option<NamedRelay>,
}

impl Options {
    pub fn take(&mut self, name: &str, argument: &Argument) -> Result<(), Complaint> {
        self.take_what_is_written(name, argument)
            .map_err(|complaint| complaint.or_at(argument.span))
    }

    fn take_what_is_written(&mut self, name: &str, argument: &Argument) -> Result<(), Complaint> {
        let Argument { data, items, .. } = argument;
        let is = |word: &str| matches!(data, Data::Symbol(held) if held == word);
        let is_on = *data == Data::Boolean(true);
        match name {
            ":new-tab-folder" => self.new_tab_folder = Some(folder_in(data)?),
            ":new-tab-command" => self.new_tab_command = Some(command_in(data)?),
            ":new-tab-resume-command" => {
                self.new_tab_resume_command = Some(resume_command_in(data)?);
            }
            ":start-agents" => {
                self.start_agents = Some(if is(":at-once") {
                    StartAgents::AtOnce
                } else {
                    StartAgents::WhenShown
                });
            }
            ":start-maximised" => self.start_maximised = Some(is_on),
            ":notifications" => self.notifications = Some(is_on),
            ":font-families" => self.font_families = Some(texts_in(data)),
            ":font-size" => self.font_size = length_in(data),
            ":window-padding-x" => self.window_padding_x = length_in(data),
            ":bright-bold" => self.bright_bold = Some(is_on),
            ":light-colors" => self.light_colors = TerminalColors::in_a_table(data, items)?,
            ":dark-colors" => self.dark_colors = TerminalColors::in_a_table(data, items)?,
            ":opacity" => self.opacity = length_in(data),
            ":cursor-shape" => {
                self.cursor_shape = Some(if is(":bar") {
                    CursorShape::Bar
                } else if is(":underline") {
                    CursorShape::Underline
                } else {
                    CursorShape::Block
                });
            }
            ":cursor-blink" => self.cursor_blinks = Some(is_on),
            ":copy-on-select" => self.copies_on_select = Some(is_on),
            ":option-key" => {
                self.option_key = Some(if is(":characters") {
                    OptionKey::Characters
                } else {
                    OptionKey::Alt
                });
            }
            ":quick-terminal-position" => {
                self.quick_terminal_position = Edge::ALL.into_iter().find(|edge| is(edge.word()));
            }
            ":quick-terminal-size" => self.quick_terminal_size = length_in(data),
            ":quick-terminal-autohide" => self.quick_terminal_autohide = Some(is_on),
            ":relay" => self.relay = Some(relay_in(data)?),
            _ => {
                return Err(Complaint::new(
                    Kind::Internal,
                    format!("the option `{name}` has no place in the app"),
                ));
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn on(self, below: &Self) -> Self {
        let resume_below = if self.new_tab_command.is_some() {
            Some(ResumeCommand::None)
        } else {
            below.new_tab_resume_command.clone()
        };
        Self {
            new_tab_folder: self.new_tab_folder.or(below.new_tab_folder.clone()),
            new_tab_command: self.new_tab_command.or(below.new_tab_command.clone()),
            new_tab_resume_command: self.new_tab_resume_command.or(resume_below),
            start_agents: self.start_agents.or(below.start_agents),
            start_maximised: self.start_maximised.or(below.start_maximised),
            notifications: self.notifications.or(below.notifications),
            font_families: self.font_families.or(below.font_families.clone()),
            font_size: self.font_size.or(below.font_size),
            window_padding_x: self.window_padding_x.or(below.window_padding_x),
            bright_bold: self.bright_bold.or(below.bright_bold),
            light_colors: self.light_colors.on(&below.light_colors),
            dark_colors: self.dark_colors.on(&below.dark_colors),
            opacity: self.opacity.or(below.opacity),
            cursor_shape: self.cursor_shape.or(below.cursor_shape),
            cursor_blinks: self.cursor_blinks.or(below.cursor_blinks),
            copies_on_select: self.copies_on_select.or(below.copies_on_select),
            option_key: self.option_key.or(below.option_key),
            quick_terminal_position: self
                .quick_terminal_position
                .or(below.quick_terminal_position),
            quick_terminal_size: self.quick_terminal_size.or(below.quick_terminal_size),
            quick_terminal_autohide: self
                .quick_terminal_autohide
                .or(below.quick_terminal_autohide),
            relay: self.relay.or(below.relay.clone()),
        }
    }

    #[must_use]
    pub fn of_the_quick_terminal(&self) -> QuickTerminalOptions {
        let without = QuickTerminalOptions::default();
        QuickTerminalOptions {
            place: PlaceAtAnEdge {
                edge: self.quick_terminal_position.unwrap_or(without.place.edge),
                percent: self.quick_terminal_size.unwrap_or(without.place.percent),
            },
            hides_without_the_keyboard: self
                .quick_terminal_autohide
                .unwrap_or(without.hides_without_the_keyboard),
        }
    }

    #[must_use]
    pub fn host_of_the_relay(&self) -> Option<RelayHost> {
        self.relay.as_ref().and_then(NamedRelay::host)
    }

    #[must_use]
    pub fn description(&self) -> Description {
        let without = Appearances::default();
        let cursor = CursorOptions::default();
        Description {
            fonts: FontOptions {
                families: self.font_families.clone().unwrap_or_default(),
                size: self.font_size,
            },
            margin_of_a_terminal: self.window_padding_x.unwrap_or_default(),
            appearances: Appearances {
                light: self.light_colors.over(without.light),
                dark: self.dark_colors.over(without.dark),
                opacity: self.opacity.unwrap_or(without.opacity),
                bold_is_bright: self.bright_bold.unwrap_or(without.bold_is_bright),
            },
            cursor: CursorOptions {
                shape: self.cursor_shape.unwrap_or(cursor.shape),
                blinks: self.cursor_blinks.unwrap_or(cursor.blinks),
            },
        }
    }
}
