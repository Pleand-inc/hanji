use std::path::Path;

use hanji_lisp::{Failure, Language, Loading};
use serde::Serialize;

use crate::configuration::awkward_views::{AwkwardView, awkward_views};
use crate::configuration::building::Building;
use crate::configuration::folder::Folder;
use crate::configuration::layers::{Layer, Layers};
use crate::configuration::loading::{LoadingLayer, LoadingStep, ReadFiles, Said};
use crate::configuration::names::{LayerName, PartName};
use crate::configuration::output::{
    IT_DID_NOT_WORK, Output, PrintedFailure, VERSION_OF_THE_JSON, failure_with_its_line,
};
use crate::configuration::shipped::{ClaudeCommands, Shipped};

const STEPS_AT_A_TIME: usize = 100_000;
const AS_JSON: &str = "--json";
const USAGE: &str = "hanji check [--json] [folder]";

#[derive(Clone, PartialEq, Eq, Debug)]
struct Found {
    layer: LayerName,
    failure: Failure,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Checked {
    files: Vec<(String, Vec<u8>)>,
    found: Vec<Found>,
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
        for Found { layer, failure } in &self.found {
            let file = &failure.place.file;
            let source = match layer {
                LayerName::User => self
                    .files
                    .iter()
                    .find(|(name, _)| name == file)
                    .map(|(_, bytes)| bytes.as_slice()),
                LayerName::Default => shipped
                    .files
                    .iter()
                    .find(|held| held.name == *file)
                    .map(|held| held.text.as_bytes()),
            };
            output.print(&failure_with_its_line(failure, source));
        }
        if self.found.is_empty() {
            for (name, _) in &self.files {
                output.print(name);
            }
        }
        output
    }

    fn loaded(
        &mut self,
        layer: LayerName,
        (loading, claude): (Box<Loading>, &ClaudeCommands),
    ) -> Result<Layer, Box<Found>> {
        let mut loading = Box::new(LoadingLayer::of(loading, claude.clone()));
        loop {
            match loading.advance(STEPS_AT_A_TIME, &mut self.said) {
                LoadingStep::GoesOn(further) => loading = further,
                LoadingStep::Loaded(loaded) => return Ok(*loaded),
                LoadingStep::Failed(failure) => return Err(Box::new(Found { layer, failure })),
            }
        }
    }

    fn layers(
        &mut self,
        read: ReadFiles,
        (language, shipped): (&Language, &Shipped),
    ) -> Result<Layers, Vec<Found>> {
        let all_of = |layer: LayerName, failures: Vec<Failure>| {
            failures
                .into_iter()
                .map(|failure| Found { layer, failure })
                .collect::<Vec<_>>()
        };
        let user = read
            .loading
            .map_err(|failures| all_of(LayerName::User, failures))?;
        let default = ReadFiles::of_the_default(language, shipped)
            .loading
            .map_err(|failures| all_of(LayerName::Default, failures))?;
        let claude = &shipped.claude;
        let default = self
            .loaded(LayerName::Default, (default, claude))
            .map_err(|found| vec![*found])?;
        self.said.clear();
        let user = self
            .loaded(LayerName::User, (user, claude))
            .map_err(|found| vec![*found])?;
        Layers::of((default, Some(user)), claude.clone())
            .map_err(|failure| all_of(LayerName::User, vec![*failure]))
    }

    fn draw(&mut self, layers: &mut Layers) {
        let views = awkward_views();
        for part in PartName::ALL {
            let layer = layers
                .from_the_user_down()
                .into_iter()
                .map(|(layer, _)| layer)
                .find(|layer| layers.part(part, *layer).is_some());
            if let Some(layer) = layer {
                let mut faults = views
                    .iter()
                    .filter_map(|awkward| self.fault_with(awkward, ((part, layer), &mut *layers)));
                let first = faults.next();
                self.found.extend(first);
            }
        }
    }

    fn fault_with(
        &mut self,
        awkward: &AwkwardView,
        (named, layers): ((PartName, LayerName), &mut Layers),
    ) -> Option<Found> {
        let mut building = Building::of(named, layers, &awkward.view)?;
        loop {
            let built = building.advance((&mut *layers, STEPS_AT_A_TIME), &mut self.said);
            if let Some(result) = built {
                let (layer, failure) = result.err()?;
                let message = format!("{}, with {}", failure.message, awkward.name);
                return Some(Found {
                    layer,
                    failure: Failure { message, ..failure },
                });
            }
        }
    }
}

fn checked(folder: &Folder, (language, shipped): (&Language, &Shipped)) -> Option<Checked> {
    let read = folder.read(language)?;
    let mut checked = Checked {
        files: read.held.clone(),
        ..Checked::default()
    };
    match checked.layers(read, (language, shipped)) {
        Ok(mut layers) => checked.draw(&mut layers),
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
    let given = folder.map(|root| Folder { root: root.into() });
    if let Some(folder) = &given
        && !folder.root.is_dir()
    {
        return Output::called_wrongly(&format!(
            "the folder {} does not exist",
            folder.root.display()
        ));
    }
    let folder = given.unwrap_or_else(|| Folder::of_the_user(home));
    if let Some(checked) = checked(&folder, known) {
        return checked.output((is_as_json, known.1));
    }
    let mut output = Output::default();
    let text = format!(
        "{} holds no init.scm, so the default configuration is used",
        folder.root.display()
    );
    if is_as_json {
        output.complain(&text);
        output.print_as_json(&Checked::default().printed());
    } else {
        output.print(&text);
    }
    output
}
