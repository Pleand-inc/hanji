use std::path::Path;

use hanji_configuration::awkward_views::{AwkwardView, awkward_views, view_with_one_tab};
use hanji_configuration::building::Building;
use hanji_configuration::command_palette::{AwkwardPalette, CommandPalette, awkward_palettes};
use hanji_configuration::drawing::{Beside, Fault};
use hanji_configuration::drawn_example::APPEARANCES;
use hanji_configuration::examples::Example;
use hanji_configuration::folders::THE_HOME;
use hanji_configuration::layers::Layers;
use hanji_configuration::lines::files::FilesOfLines;
use hanji_configuration::lines::left_out::{LeftOut, MOST_LISTED, told_of_those_not_listed};
use hanji_configuration::loaded::{
    fault_with_its_line, layers_of, left_out_without_the_scheme_files,
};
use hanji_configuration::loading::Said;
use hanji_configuration::names::{LayerName, PartName};
use hanji_configuration::output::{IT_DID_NOT_WORK, Output, PrintedFailure, VERSION_OF_THE_JSON};
use hanji_configuration::search::{AwkwardSearch, awkward_searches_for_a_word};
use hanji_configuration::settings::{AwkwardSettings, OptionsAreSet, Settings, awkward_settings};
use hanji_configuration::shipped::Shipped;
use hanji_configuration::view::View;
use hanji_lisp::{Failure, Language};
use serde::Serialize;

use crate::configuration::folder::Folder;

const AS_JSON: &str = "--json";
const USAGE: &str = "hanji check [--json] [folder]";
const FOLDERS_USED_BEFORE: [&str; 3] = ["~/work/shop", "/usr/share", "~/a folder with a long name"];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Checked {
    files: Vec<(String, Vec<u8>)>,
    found: Vec<Fault>,
    left_out: Vec<Fault>,
    said: Vec<Said>,
}

#[derive(Serialize)]
struct Printed {
    version: u32,
    works: bool,
    files: Vec<String>,
    errors: Vec<PrintedFailure>,
}

fn faults_of(left_out: impl IntoIterator<Item = LeftOut>) -> Vec<Fault> {
    let failures = left_out.into_iter().map(|left_out| left_out.failure);
    failures
        .map(|failure| Fault {
            layer: LayerName::User,
            failure,
        })
        .collect()
}

impl Checked {
    fn works(&self) -> bool {
        self.found.is_empty() && self.left_out.is_empty()
    }

    fn printed(&self) -> Printed {
        let errors = self.found.iter().chain(&self.left_out);
        Printed {
            version: VERSION_OF_THE_JSON,
            works: self.works(),
            files: self.files.iter().map(|(name, _)| name.clone()).collect(),
            errors: errors
                .map(|found| PrintedFailure::from(&found.failure))
                .collect(),
        }
    }

    fn output(&self, (is_as_json, shipped): (bool, &Shipped)) -> Output {
        let mut output = Output::default();
        for Said { text, place } in &self.said {
            output.complain(&format!("{place}: {text}"));
        }
        if !self.works() {
            output.status = IT_DID_NOT_WORK;
        }
        if is_as_json {
            output.print_as_json(&self.printed());
            return output;
        }
        let listed = self.left_out.iter().take(MOST_LISTED);
        for fault in self.found.iter().chain(listed) {
            output.print(&fault_with_its_line(fault, (&self.files, shipped)));
        }
        if let Some(others) = told_of_those_not_listed(self.left_out.len()) {
            output.print(&others);
        }
        if self.works() {
            for (name, _) in &self.files {
                output.print(name);
            }
        }
        output
    }

    fn build_the_parts(&mut self, layers: &mut Layers) {
        for part in PartName::ALL {
            if let Some(layer) = layers.layer_of_the_part(part) {
                let all_shown = shown_in_the_check(part, layers);
                let first = all_shown.into_iter().find_map(|shown| {
                    let shows = (&shown.view, &shown.beside);
                    let building = Building::of((part, layer), layers, shows)?;
                    let fault = building.to_its_end(layers, &mut self.said).err()?;
                    Some(with_the_ending(*fault, &format!("with {}", shown.name)))
                });
                self.found.extend(first);
            }
        }
    }

    fn build_the_examples(&mut self, layers: &mut Layers) {
        for Example { name, .. } in layers.examples() {
            let first = APPEARANCES.into_iter().find_map(|(appearance, word)| {
                let built = layers.build_the_example((&name, appearance), &mut self.said)?;
                let place = format!("in the example `{name}` in the {word} appearance");
                Some(with_the_ending(*built.err()?, &place))
            });
            self.found.extend(first);
        }
    }

    fn note_what_did_not_load(
        &mut self,
        found: Vec<Fault>,
        (lines, known): (&FilesOfLines, (&Language, &Shipped)),
    ) {
        self.found = found;
        match left_out_without_the_scheme_files(lines, known) {
            Ok(left_out) => self.left_out = faults_of(left_out),
            Err(of_the_default) => {
                for fault in of_the_default {
                    if !self.found.contains(&fault) {
                        self.found.push(fault);
                    }
                }
            }
        }
    }
}

struct ShownInTheCheck {
    name: String,
    view: View,
    beside: Beside,
}

fn with_one_tab_and(name: &str, beside: Beside) -> ShownInTheCheck {
    ShownInTheCheck {
        name: name.to_owned(),
        view: view_with_one_tab(),
        beside,
    }
}

fn shown_in_the_check(part: PartName, layers: &Layers) -> Vec<ShownInTheCheck> {
    let with_each_view = |ending: &str| {
        let views = awkward_views().into_iter();
        let shown = views.map(|AwkwardView { name, view }| ShownInTheCheck {
            name: format!("{name}{ending}"),
            view,
            beside: Beside {
                settings: Some(Settings {
                    options_are_set: OptionsAreSet::InNoFile,
                    ..Settings::default()
                }),
                folders_to_start_in: Some(vec![THE_HOME.to_owned()]),
                command_palette: Some(CommandPalette::of(layers)),
                ..Beside::default()
            },
        });
        shown.collect::<Vec<_>>()
    };
    match part {
        PartName::Window | PartName::TabBar | PartName::AgentList => with_each_view(""),
        PartName::FindBar => {
            let searches = awkward_searches_for_a_word().into_iter();
            let with_a_word = searches.map(|AwkwardSearch { name, search }| {
                let beside = Beside {
                    search: Some(search),
                    ..Beside::default()
                };
                with_one_tab_and(name, beside)
            });
            with_each_view(" and the empty field")
                .into_iter()
                .chain(with_a_word)
                .collect()
        }
        PartName::Settings => {
            let settings = awkward_settings().into_iter();
            let with_other_options = settings.map(|AwkwardSettings { name, settings }| {
                let beside = Beside {
                    settings: Some(settings),
                    ..Beside::default()
                };
                with_one_tab_and(name, beside)
            });
            with_each_view(" and every option free")
                .into_iter()
                .chain(with_other_options)
                .collect()
        }
        PartName::FirstStart => {
            let used_before = FOLDERS_USED_BEFORE.into_iter().chain([THE_HOME]);
            let beside = Beside {
                folders_to_start_in: Some(used_before.map(str::to_owned).collect()),
                ..Beside::default()
            };
            with_each_view(" and the home folder alone")
                .into_iter()
                .chain([with_one_tab_and("three folders used before", beside)])
                .collect()
        }
        PartName::CommandPalette => {
            let palettes = awkward_palettes(layers).into_iter();
            let with_other_commands = palettes.map(|AwkwardPalette { name, palette }| {
                let beside = Beside {
                    command_palette: Some(palette),
                    ..Beside::default()
                };
                with_one_tab_and(name, beside)
            });
            with_each_view(" and the empty field")
                .into_iter()
                .chain(with_other_commands)
                .collect()
        }
    }
}

fn with_the_ending(fault: Fault, ending: &str) -> Fault {
    let Fault { layer, failure } = fault;
    let message = format!("{}, {ending}", failure.message);
    Fault {
        layer,
        failure: Failure { message, ..failure },
    }
}

fn checked(folder: &Folder, known: (&Language, &Shipped)) -> Option<Checked> {
    let read = folder.read(known.0)?;
    let mut checked = Checked {
        files: read.held.clone(),
        ..Checked::default()
    };
    let lines = read.lines.clone();
    match layers_of(Some(read), known, &mut checked.said) {
        Ok(mut layers) => {
            checked.left_out = faults_of(layers.lines.left_out().cloned());
            checked.build_the_parts(&mut layers);
            checked.build_the_examples(&mut layers);
        }
        Err(found) => checked.note_what_did_not_load(found, (&lines, known)),
    }
    Some(checked)
}

#[must_use]
pub fn check(arguments: &[String], home: &Path, known: (&Language, &Shipped)) -> Output {
    let is_as_json = arguments.iter().any(|argument| argument == AS_JSON);
    let mut others = arguments.iter().filter(|argument| *argument != AS_JSON);
    let folder = others.next();
    let unknown = folder
        .filter(|name| name.starts_with('-'))
        .or(others.next());
    if let Some(unknown) = unknown {
        return Output::called_wrongly(&format!("`{unknown}` is not known; {USAGE}"));
    }
    let folder = match Folder::given_or_of_the_user(folder, home) {
        Ok(folder) => folder,
        Err(missing) => return Output::called_wrongly(&missing.to_string()),
    };
    if let Some(checked) = checked(&folder, known) {
        return checked.output((is_as_json, known.1));
    }
    let mut output = Output::default();
    let text = folder.told_without_a_configuration();
    if is_as_json {
        output.complain(&text);
        output.print_as_json(&Checked::default().printed());
    } else {
        output.print(&text);
    }
    output
}
