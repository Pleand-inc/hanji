use hanji_lisp::Data;
use hanji_protocol::tabs::Command;

use crate::description::CursorShape;
use crate::description::POINTS_WITHOUT_A_SETTING;
use crate::layers::Layers;
use crate::loading::{FILE_OF_THE_SETTINGS, FIRST_FILE, list_of};
use crate::numbers::data_of;
use crate::offers::names_of_the_options;
use crate::options::{OptionKey, Options, ResumeCommand, StartAgents};
use crate::terminal::colors::{Colors, Rgb};
use crate::view::{or_false, table, text, word};

pub const NEW_TAB_FOLDER: &str = ":new-tab-folder";
pub const NOTIFICATIONS: &str = ":notifications";
pub const FONT_SIZE: &str = ":font-size";
const BY_THE_DEFAULT_CONFIGURATION: &str = ":default-configuration";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum OptionsAreSet {
    #[default]
    AsTheFilesSay,
    InNoFile,
    InTheFirstFile,
    ByTheDefaultConfiguration,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Settings {
    pub options_are_set: OptionsAreSet,
    pub size_of_the_text: Option<f32>,
    pub refuses_the_notifications: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AwkwardSettings {
    pub name: &'static str,
    pub settings: Settings,
}

impl Settings {
    fn where_it_is_set(&self, name: &str, layers: &Layers) -> Data {
        let of_a_file = |file: Option<String>| or_false(file.as_deref().map(text));
        match self.options_are_set {
            OptionsAreSet::AsTheFilesSay => of_a_file(layers.file_of_the_person_that_sets(name)),
            OptionsAreSet::InNoFile => of_a_file(None),
            OptionsAreSet::InTheFirstFile => of_a_file(Some(FIRST_FILE.to_owned())),
            OptionsAreSet::ByTheDefaultConfiguration => word(BY_THE_DEFAULT_CONFIGURATION),
        }
    }

    fn table_of(&self, name: &str, layers: &Layers) -> Data {
        let set_in = self.where_it_is_set(name, layers);
        let can_be_chosen = set_in == Data::Boolean(false);
        let drawn = self
            .size_of_the_text
            .filter(|_| can_be_chosen && name == FONT_SIZE);
        let value = drawn.map_or_else(|| value_of(name, &layers.options), data_of);
        let is_refused = self.refuses_the_notifications && name == NOTIFICATIONS;
        table(vec![
            (":option", word(name)),
            (":value", value),
            (":set-in", set_in),
            (":refused", Data::Boolean(is_refused)),
        ])
    }

    #[must_use]
    pub fn data(&self, layers: &Layers) -> Data {
        let names = names_of_the_options().into_iter();
        Data::List(names.map(|name| self.table_of(name, layers)).collect())
    }
}

impl Layers {
    #[must_use]
    pub fn a_file_sets(&self, option: &str) -> bool {
        self.user.as_ref().is_some_and(|user| {
            user.definitions.place_of_the_option(option).is_some()
                || self.file_of_the_line_that_sets(option).is_some()
        })
    }

    #[must_use]
    pub fn file_of_the_person_that_sets(&self, option: &str) -> Option<String> {
        let user = self.user.as_ref()?;
        let Some(set_at) = user.definitions.place_of_the_option(option) else {
            return self.file_of_the_line_that_sets(option);
        };
        let file = user.configuration.place_of(set_at).file;
        Some(file).filter(|file| file != FILE_OF_THE_SETTINGS)
    }
}

pub(super) fn text_of_a_color(color: Rgb) -> String {
    let Rgb { red, green, blue } = color;
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn written(color: Rgb) -> Data {
    Data::Text(text_of_a_color(color))
}

fn table_of_the_colors(colors: &Colors) -> Data {
    let written_or_false = |color: Option<Rgb>| or_false(color.map(written));
    table(vec![
        (":foreground", written(colors.text)),
        (":bold", written_or_false(colors.bold)),
        (":background", written(colors.background)),
        (":cursor", written(colors.cursor)),
        (":cursor-text", written_or_false(colors.cursor_text)),
        (":selection", written(colors.selection)),
        (":selection-text", written_or_false(colors.selection_text)),
        (
            ":palette",
            Data::List(colors.named.iter().copied().map(written).collect()),
        ),
    ])
}

pub(super) fn value_of(name: &str, options: &Options) -> Data {
    let is_on = |option: Option<bool>| Data::Boolean(option == Some(true));
    let command = |Command { program, arguments }: Command| {
        let words: Vec<String> = [program].into_iter().chain(arguments).collect();
        list_of(&words)
    };
    let description = options.description();
    let quick_terminal = options.of_the_quick_terminal();
    match name {
        NEW_TAB_FOLDER => or_false(options.new_tab_folder.as_deref().map(text)),
        ":new-tab-command" => or_false(options.new_tab_command.clone().map(command)),
        ":new-tab-resume-command" => {
            let resume = options.new_tab_resume_command.as_ref();
            or_false(resume.and_then(ResumeCommand::command).map(command))
        }
        ":start-agents" => word(match options.start_agents {
            Some(StartAgents::AtOnce) => ":at-once",
            Some(StartAgents::WhenShown) | None => ":when-shown",
        }),
        ":start-maximised" => is_on(options.start_maximised),
        NOTIFICATIONS => is_on(options.notifications),
        ":font-families" => list_of(&description.fonts.families),
        FONT_SIZE => data_of(options.font_size.unwrap_or(POINTS_WITHOUT_A_SETTING)),
        ":window-padding-x" => data_of(description.margin_of_a_terminal),
        ":bright-bold" => is_on(options.bright_bold),
        ":light-colors" => table_of_the_colors(&description.appearances.light),
        ":dark-colors" => table_of_the_colors(&description.appearances.dark),
        ":opacity" => data_of(description.appearances.opacity),
        ":cursor-shape" => word(match description.cursor.shape {
            CursorShape::Block => ":block",
            CursorShape::Bar => ":bar",
            CursorShape::Underline => ":underline",
        }),
        ":cursor-blink" => Data::Boolean(description.cursor.blinks),
        ":copy-on-select" => is_on(options.copies_on_select),
        ":option-key" => word(match options.option_key {
            Some(OptionKey::Characters) => ":characters",
            Some(OptionKey::Alt) | None => ":alt",
        }),
        ":quick-terminal-position" => word(quick_terminal.place.edge.word()),
        ":quick-terminal-size" => data_of(quick_terminal.place.percent),
        ":quick-terminal-autohide" => Data::Boolean(quick_terminal.hides_without_the_keyboard),
        ":relay" => {
            let host = options.host_of_the_relay();
            or_false(host.map(|host| text(host.as_written())))
        }
        _ => Data::Boolean(false),
    }
}

#[must_use]
pub fn awkward_settings() -> [AwkwardSettings; 3] {
    let with = |name: &'static str, options_are_set: OptionsAreSet| AwkwardSettings {
        name,
        settings: Settings {
            options_are_set,
            ..Settings::default()
        },
    };
    let refused = with("the notifications refused", OptionsAreSet::InNoFile);
    [
        with(
            "every option set in `init.scm`",
            OptionsAreSet::InTheFirstFile,
        ),
        with(
            "every option under `:default-configuration`",
            OptionsAreSet::ByTheDefaultConfiguration,
        ),
        AwkwardSettings {
            settings: Settings {
                refuses_the_notifications: true,
                ..refused.settings
            },
            ..refused
        },
    ]
}
