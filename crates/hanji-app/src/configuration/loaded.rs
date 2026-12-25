use hanji_lisp::{Failure, Language, Loading};

use crate::configuration::building::STEPS_AT_A_TIME;
use crate::configuration::drawing::Fault;
use crate::configuration::layers::{Layer, Layers};
use crate::configuration::loading::{LoadingLayer, LoadingStep, ReadFiles, Said};
use crate::configuration::names::LayerName;
use crate::configuration::output::failure_with_its_line;
use crate::configuration::shipped::{ClaudeCommands, Shipped};

fn all_of(layer: LayerName, failures: Vec<Failure>) -> Vec<Fault> {
    let failures = failures.into_iter();
    failures.map(|failure| Fault { layer, failure }).collect()
}

pub(super) fn loaded(
    loading: Box<Loading>,
    claude: &ClaudeCommands,
    said: &mut Vec<Said>,
) -> Result<Layer, Vec<Failure>> {
    let mut loading = Box::new(LoadingLayer::of(loading, claude.clone()));
    loop {
        match loading.advance(STEPS_AT_A_TIME, said) {
            LoadingStep::GoesOn(further) => loading = further,
            LoadingStep::Loaded(loaded) => return Ok(*loaded),
            LoadingStep::Failed(failure) => return Err(vec![failure]),
        }
    }
}

pub fn layers_of(
    user: Option<ReadFiles>,
    (language, shipped): (&Language, &Shipped),
    said: &mut Vec<Said>,
) -> Result<Layers, Vec<Fault>> {
    let claude = &shipped.claude;
    let user = user
        .map(|read| read.loading)
        .transpose()
        .map_err(|failures| all_of(LayerName::User, failures))?;
    let default = ReadFiles::of_the_default(language, shipped)
        .loading
        .and_then(|loading| loaded(loading, claude, &mut Vec::new()))
        .map_err(|failures| all_of(LayerName::Default, failures))?;
    let of_the_checks = if user.is_some() {
        LayerName::User
    } else {
        LayerName::Default
    };
    let user = user
        .map(|loading| loaded(loading, claude, said))
        .transpose()
        .map_err(|failures| all_of(LayerName::User, failures))?;
    Layers::of((default, user), claude.clone())
        .map_err(|failure| all_of(of_the_checks, vec![*failure]))
}

#[must_use]
pub fn fault_with_its_line(
    fault: &Fault,
    (files_of_the_user, shipped): (&[(String, Vec<u8>)], &Shipped),
) -> String {
    let Fault { layer, failure } = fault;
    let file = &failure.place.file;
    let source = match layer {
        LayerName::User => files_of_the_user
            .iter()
            .find(|(name, _)| name == file)
            .map(|(_, bytes)| bytes.as_slice()),
        LayerName::Default => shipped
            .files
            .iter()
            .find(|held| held.name == *file)
            .map(|held| held.text.as_bytes()),
    };
    failure_with_its_line(failure, source)
}
