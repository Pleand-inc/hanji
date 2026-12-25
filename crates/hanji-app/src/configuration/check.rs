use std::path::Path;

use hanji_lisp::{Failure, Language};
use serde::Serialize;

use crate::configuration::awkward_views::{AwkwardView, awkward_views, view_with_one_tab};
use crate::configuration::building::Building;
use crate::configuration::drawing::{Beside, Fault};
use crate::configuration::examples::Example;
use crate::configuration::folder::Folder;
use crate::configuration::layers::Layers;
use crate::configuration::loaded::{fault_with_its_line, layers_of};
use crate::configuration::loading::Said;
use crate::configuration::names::PartName;
use crate::configuration::output::{IT_DID_NOT_WORK, Output, PrintedFailure, VERSION_OF_THE_JSON};
use crate::configuration::search::{AwkwardSearch, awkward_searches_for_a_word};
use crate::configuration::settings::{AwkwardSettings, OptionsAreSet, Settings, awkward_settings};
use crate::configuration::shipped::Shipped;
use crate::configuration::view::View;
use crate::pipe::told::Appearance;

const AS_JSON: &str = "--json";
const USAGE: &str = "hanji check [--json] [folder]";
pub(super) const APPEARANCES: [(Appearance, &str); 2] =
    [(Appearance::Light, "light"), (Appearance::Dark, "dark")];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Checked {
    files: Vec<(String, Vec<u8>)>,
    found: Vec<Fault>,
    said: Vec<Said>,
}

#[derive(Serialize)]
struct Printed {
    version: u32,
    works: bool,
    files: Vec<String>,
    errors: Vec<PrintedFailure>,
}

impl Checked {
    fn printed(&self) -> Printed {
        Printed {
            version: VERSION_OF_THE_JSON,
            works: self.found.is_empty(),
            files: self.files.iter().map(|(name, _)| name.clone()).collect(),
            errors: self
                .found
                .iter()
                .map(|found| PrintedFailure::from(&found.failure))
                .collect(),
        }
    }

    fn output(&self, (is_as_json, shipped): (bool, &Shipped)) -> Output {
        let mut output = Output::default();
        for Said { text, place } in &self.said {
            output.complain(&format!("{place}: {text}"));
        }
        if !self.found.is_empty() {
            output.status = IT_DID_NOT_WORK;
        }
        if is_as_json {
            output.print_as_json(&self.printed());
            return output;
        }
        for fault in &self.found {
            output.print(&fault_with_its_line(fault, (&self.files, shipped)));
        }
        if self.found.is_empty() {
            for (name, _) in &self.files {
                output.print(name);
            }
        }
        output
    }

    fn build_the_parts(&mut self, layers: &mut Layers) {
        for part in PartName::ALL {
            if let Some(layer) = layers.layer_of_the_part(part) {
                let first = shown_in_the_check(part).into_iter().find_map(|shown| {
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

fn shown_in_the_check(part: PartName) -> Vec<ShownInTheCheck> {
    let with_each_view = |ending: &str| {
        let views = awkward_views().into_iter();
        let shown = views.map(|AwkwardView { name, view }| ShownInTheCheck {
            name: format!("{name}{ending}"),
            view,
            beside: Beside {
                search: None,
                settings: Some(Settings {
                    options_are_set: OptionsAreSet::InNoFile,
                    ..Settings::default()
                }),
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
                    settings: None,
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
                    search: None,
                    settings: Some(settings),
                };
                with_one_tab_and(name, beside)
            });
            with_each_view(" and every option free")
                .into_iter()
                .chain(with_other_options)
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
    match layers_of(Some(read), known, &mut checked.said) {
        Ok(mut layers) => {
            checked.build_the_parts(&mut layers);
            checked.build_the_examples(&mut layers);
        }
        Err(found) => checked.found = found,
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
