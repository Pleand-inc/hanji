#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Instant;

use hanji_app::configuration::tools::Tool;
use hanji_configuration::definitions::Order;
use hanji_configuration::description::CursorShape;
use hanji_configuration::drawing::Drawing;
use hanji_configuration::keys::Combination;
use hanji_configuration::layers::{Layer, Layers};
use hanji_configuration::loaded::layers_of;
use hanji_configuration::loading::{ReadFiles, list_of};
use hanji_configuration::names::PartName;
use hanji_configuration::offers;
use hanji_configuration::options::{OptionKey, Options, StartAgents, TerminalColors};
use hanji_configuration::quick_terminal::Edge;
use hanji_configuration::relay::NamedRelay;
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::settings::{OptionsAreSet, Settings};
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_configuration::terminal::colors::Appearances;
use hanji_configuration::tree::Trees;
use hanji_configuration::view::{Condition, View, ViewedTab};
use hanji_lisp::{Content, Data, Language, Reply, Spent, Turn};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::Tab;
use serde::Deserialize;

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hook {
    #[serde(rename = "type")]
    kind: String,
    command: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HooksOfAMatcher {
    hooks: Vec<Hook>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsOfClaudeCode {
    hooks: BTreeMap<String, Vec<HooksOfAMatcher>>,
}

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../configuration");
#[cfg(windows)]
const FILE_OF_THE_SYSTEM: &str = "windows/system.scm";
#[cfg(not(windows))]
const FILE_OF_THE_SYSTEM: &str = "system.scm";
#[cfg(windows)]
const DESCRIBED_FAMILIES: [&str; 0] = [];
#[cfg(not(windows))]
const DESCRIBED_FAMILIES: [&str; 2] = ["Menlo", "Apple SD Gothic Neo"];
const KIBIBYTE: usize = 1_024;
const MEBIBYTE: usize = 1_024 * KIBIBYTE;
const MOST_SLICES: usize = 100_000;
const STEPS_AT_A_TIME: usize = 10_000;

fn language() -> Language {
    offers::language().unwrap()
}

fn shipped() -> Shipped {
    Shipped::with_the_default(ClaudeCommands::reporting_through("/hanji-holder report"))
}

fn view_with_two_tabs() -> View {
    let tabs = [(11, "하나"), (12, "둘")].map(|(number, name)| ViewedTab {
        tab: Tab {
            number: TabNumber(number),
            name: name.to_owned(),
            place: String::new(),
            folder: "~/work".to_owned(),
            agent: TerminalNumber(number * 10),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: false,
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    });
    View {
        selected: Some(TabNumber(11)),
        tabs: tabs.into(),
        ..View::default()
    }
}

fn started(start: Start) -> Runtime {
    let mut runtime = Runtime::of((language(), shipped()), view_with_two_tabs(), start);
    let now = Instant::now();
    for _ in 0..MOST_SLICES {
        if !runtime.has_work() && !runtime.wants_a_frame() {
            return runtime;
        }
        runtime.a_frame_is_due();
        runtime.advance(now);
    }
    panic!("the runtime does not come to rest");
}

fn options() -> Options {
    let runtime = started(Start::WithTheDefault);
    runtime.layers().options.clone()
}

fn spent_on_loading() -> Spent {
    let read = ReadFiles::of_the_default(&language(), &shipped());
    let mut loading = read.loading.unwrap();
    loop {
        match loading.advance(STEPS_AT_A_TIME) {
            Turn::Paused => {}
            Turn::Asked(call) => {
                let data = if call.name.starts_with("claude-") {
                    list_of(&["claude".to_owned()])
                } else {
                    Data::Boolean(true)
                };
                loading.reply(Reply::Value(data));
            }
            Turn::Ended(result) => {
                result.unwrap();
                return loading.spent();
            }
        }
    }
}

fn files_in_the_folder() -> Vec<SourceFile> {
    let entries = fs::read_dir(FOLDER).unwrap().map(|entry| entry.unwrap());
    let mut files: Vec<SourceFile> = entries
        .filter(|entry| entry.path().is_file())
        .map(|entry| SourceFile {
            name: entry.file_name().into_string().unwrap(),
            text: fs::read_to_string(entry.path()).unwrap(),
        })
        .collect();
    let of_the_system = Path::new(FOLDER).join(FILE_OF_THE_SYSTEM);
    let shipped = files.iter_mut().find(|file| file.name == "system.scm");
    shipped.unwrap().text = fs::read_to_string(of_the_system).unwrap();
    files.sort_by(|one, other| one.name.cmp(&other.name));
    files
}

fn deepest_nesting_in(text: &str) -> usize {
    let mut open = 0_usize;
    let mut deepest = 0;
    for letter in text.chars() {
        if letter == '(' {
            open += 1;
            deepest = deepest.max(open);
        } else if letter == ')' {
            open -= 1;
        }
    }
    deepest
}

fn names_of_the_commands(layer: &Layer) -> Vec<String> {
    let commands = &layer.definitions.commands;
    commands.iter().map(|(name, _)| name.clone()).collect()
}

fn names_of_the_examples(layers: &Layers) -> Vec<String> {
    let examples = layers.examples().into_iter();
    examples.map(|example| example.name).collect()
}

fn orders_of_the_keys(layer: &Layer, layers: &Layers) -> Vec<(Combination, Order)> {
    let bindings = &layer.definitions.bindings;
    bindings
        .iter()
        .map(|binding| (binding.key, layers.order_of(binding.key).unwrap().clone()))
        .collect()
}

struct Written {
    folder: PathBuf,
}

fn trees_of_the_five_parts(user: Option<ReadFiles>) -> Trees {
    let mut said = Vec::new();
    let mut layers = layers_of(user, (&language(), &shipped()), &mut said).unwrap();
    let mut drawing = Drawing::on_trial(view_with_two_tabs());
    drawing.beside.settings = Some(Settings {
        options_are_set: OptionsAreSet::InNoFile,
        ..Settings::default()
    });
    while !drawing.advance((&mut layers, STEPS_AT_A_TIME), &mut said) {}
    assert_eq!(drawing.faults, []);
    drawing.trees
}

impl Written {
    fn by_the_tool() -> Self {
        Self::into_a_folder(false)
    }

    fn into_a_folder(is_there: bool) -> Self {
        let name = format!(
            "hanji-default-{}-{:?}",
            process::id(),
            thread::current().id()
        );
        let folder = env::temp_dir().join(name);
        if is_there {
            fs::create_dir_all(&folder).unwrap();
        }
        let arguments = [folder.to_str().unwrap().to_owned()];
        let output = Tool::WriteDefault.run(
            (&arguments, &mut "".as_bytes()),
            (Path::new("/no-home"), &language(), &shipped()),
        );
        assert_eq!((output.status, output.errors.as_str()), (0, ""));
        Self { folder }
    }

    fn read(&self) -> ReadFiles {
        ReadFiles::read(&language(), |name| {
            Content::Bytes(fs::read(self.folder.join(name)).unwrap())
        })
    }
}

impl Drop for Written {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.folder).unwrap_or_else(drop);
    }
}

#[test]
fn the_app_holds_each_file_of_the_folder() {
    let mut held = shipped().files;
    held.sort_by(|one, other| one.name.cmp(&other.name));

    assert_eq!(held, files_in_the_folder());
}

#[test]
fn one_file_of_the_default_is_replaced_by_another_text() {
    let other = "(define tokens 1)";

    let changed = shipped().with_the_text("tokens.scm", other).unwrap();

    let is_the_other = |file: &SourceFile| file.text == other;
    let replaced: Vec<SourceFile> = changed.files.into_iter().filter(is_the_other).collect();
    assert_eq!(replaced.len(), 1);
    assert_eq!(replaced[0].name, "tokens.scm");
    assert_eq!(shipped().with_the_text("no-such-file.scm", other), None);
}

#[test]
fn the_default_loads_and_reads_each_file_that_the_app_holds() {
    let read = ReadFiles::of_the_default(&language(), &shipped());

    let mut names: Vec<String> = shipped().files.into_iter().map(|file| file.name).collect();
    let mut read_names = read.asked.clone();
    names.sort();
    read_names.sort();
    assert_eq!(read_names, names);
    assert!(read.loading.is_ok());
}

#[test]
fn the_default_defines_each_part() {
    let runtime = started(Start::WithTheDefault);

    let parts = &runtime.layers().default.definitions.parts;
    for part in PartName::ALL {
        assert!(parts.iter().any(|(held, _)| *held == part), "{part:?}");
    }
}

#[test]
fn loading_takes_at_most_half_of_each_limit() {
    let spent = spent_on_loading();

    assert!(spent.steps <= 500_000, "{spent:?}");
    assert!(spent.bytes <= 8 * MEBIBYTE, "{spent:?}");
    assert!(spent.deepest <= 5_000, "{spent:?}");
}

#[test]
fn all_that_loading_takes_fits_in_what_the_values_that_stay_may_hold() {
    let spent = spent_on_loading();

    assert!(spent.bytes <= MEBIBYTE, "{spent:?}");
}

#[test]
fn the_text_takes_at_most_half_of_each_limit() {
    let files = shipped().files;

    assert!(files.len() <= 32);
    let all: usize = files.iter().map(|file| file.text.len()).sum();
    assert!(all <= 2 * MEBIBYTE);
    for SourceFile { name, text } in &files {
        assert!(text.len() <= 512 * KIBIBYTE, "{name}");
        assert!(deepest_nesting_in(text) <= 128, "{name}");
    }
}

#[test]
fn the_default_declares_at_most_half_of_the_values() {
    let runtime = started(Start::WithTheDefault);

    assert!(runtime.layers().default.definitions.values.len() <= 128);
}

#[test]
fn a_new_tab_gets_the_home_folder_and_the_commands_of_claude_code() {
    let options = options();
    let words = |command: hanji_protocol::tabs::Command| {
        let mut words = vec![command.program];
        words.extend(command.arguments);
        words
    };

    assert_eq!(options.new_tab_folder.as_deref(), Some("~/"));
    let ClaudeCommands { start, resume } = shipped().claude;
    assert_eq!(options.new_tab_command.map(words), Some(start));
    let resume_command = options.new_tab_resume_command.unwrap().command();
    assert_eq!(resume_command.map(words), Some(resume));
}

#[test]
fn both_commands_of_claude_code_report_each_session_and_each_prompt() {
    let report = "'/a \"b\"/hanji-holder' report";
    let ClaudeCommands { start, resume } = ClaudeCommands::reporting_through(report);

    let reports = vec![HooksOfAMatcher {
        hooks: vec![Hook {
            kind: "command".to_owned(),
            command: report.to_owned(),
        }],
    }];
    let hooks = BTreeMap::from(
        ["SessionStart", "UserPromptSubmit"].map(|event| (event.to_owned(), reports.clone())),
    );
    for words in [start, resume] {
        let place = words.iter().position(|word| word == "--settings").unwrap();
        let settings: SettingsOfClaudeCode = serde_json::from_str(&words[place + 1]).unwrap();
        assert_eq!(settings.hooks, hooks, "{words:?}");
    }
}

#[test]
fn the_other_options_have_the_values_of_the_spec() {
    let options = options();

    assert_eq!(options.start_agents, Some(StartAgents::WhenShown));
    assert_eq!(options.start_maximised, Some(false));
    assert_eq!(options.notifications, Some(true));
    assert_eq!(options.description().fonts.families, DESCRIBED_FAMILIES);
    assert_eq!(options.font_size, Some(14.0));
    assert_eq!(options.window_padding_x, Some(8.0));
    assert_eq!(options.bright_bold, Some(false));
    assert_eq!(options.opacity, Some(1.0));
    assert_eq!(options.cursor_shape, Some(CursorShape::Block));
    assert_eq!(options.cursor_blinks, Some(false));
    assert_eq!(options.copies_on_select, Some(true));
    assert_eq!(options.option_key, Some(OptionKey::Alt));
    assert_eq!(options.quick_terminal_position, Some(Edge::Top));
    assert_eq!(options.quick_terminal_size, Some(40.0));
    assert_eq!(options.quick_terminal_autohide, Some(true));
    assert_eq!(options.relay, Some(NamedRelay::None));
}

#[test]
fn the_default_sets_the_colours_that_the_app_has_without_a_configuration() {
    let options = options();

    assert_ne!(options.light_colors, TerminalColors::default());
    assert_ne!(options.dark_colors, TerminalColors::default());
    assert_eq!(options.description().appearances, Appearances::default());
}

#[test]
fn the_files_of_write_default_give_what_the_app_has_without_them() {
    let written = Written::by_the_tool();
    let with_them = started(Start::With {
        user: Some(written.read()),
        copy: None,
    });
    let without = started(Start::WithTheDefault);

    let user = with_them.layers().user.as_ref().unwrap();
    let default = &without.layers().default;
    assert_eq!(names_of_the_commands(user), names_of_the_commands(default));
    assert_eq!(
        orders_of_the_keys(user, with_them.layers()),
        orders_of_the_keys(default, without.layers())
    );
    assert_eq!(user.definitions.options, default.definitions.options);
    let examples = names_of_the_examples(with_them.layers());
    assert_ne!(examples.len(), 0);
    assert_eq!(examples, names_of_the_examples(without.layers()));
    let trees = trees_of_the_five_parts(Some(written.read()));
    assert_eq!(trees, trees_of_the_five_parts(None));
    for part in PartName::ALL {
        assert!(trees.of(part).is_some(), "{part:?}");
    }
}

#[test]
fn write_default_fills_a_missing_and_an_empty_folder_without_a_file_of_the_settings() {
    for makes_the_folder in [false, true] {
        let written = Written::into_a_folder(makes_the_folder);

        assert!(written.folder.join("init.scm").exists());
        assert!(!written.folder.join("settings.scm").exists());
    }
}
