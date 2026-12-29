use hanji_lisp::{Failure, Language};

use crate::building::STEPS_AT_A_TIME;
use crate::drawing::Fault;
use crate::layers::{Layer, Layers};
use crate::lines::files::{FilesOfLines, JudgedLines};
use crate::lines::left_out::LeftOut;
use crate::loading::{LoadingLayer, LoadingStep, ReadFiles, Said};
use crate::names::LayerName;
use crate::output::failure_with_its_line;
use crate::shipped::Shipped;

fn all_of(layer: LayerName, failures: Vec<Failure>) -> Vec<Fault> {
    let failures = failures.into_iter();
    failures.map(|failure| Fault { layer, failure }).collect()
}

pub(super) fn loaded(loading: LoadingLayer, said: &mut Vec<Said>) -> Result<Layer, Vec<Failure>> {
    let mut loading = Box::new(loading);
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
    let (user, lines) = match user {
        Some(read) => {
            let loading = read
                .loading
                .map_err(|failures| all_of(LayerName::User, failures))?;
            (Some(loading), read.lines.judged(shipped))
        }
        None => (None, JudgedLines::default()),
    };
    let default = ReadFiles::of_the_default_with(&lines, (language, shipped))
        .loading
        .and_then(|loading| {
            let loading = LoadingLayer::of_the_default(loading, claude.clone());
            loaded(loading, &mut Vec::new())
        })
        .map_err(|failures| all_of(LayerName::Default, failures))?;
    let of_the_checks = if user.is_some() {
        LayerName::User
    } else {
        LayerName::Default
    };
    let user = user
        .map(|loading| loaded(LoadingLayer::of(loading, claude.clone()), said))
        .transpose()
        .map_err(|failures| all_of(LayerName::User, failures))?;
    Layers::with_the_lines((default, user), claude.clone(), &lines)
        .map_err(|failure| all_of(of_the_checks, vec![*failure]))
}

pub fn left_out_without_the_scheme_files(
    lines: &FilesOfLines,
    (language, shipped): (&Language, &Shipped),
) -> Result<Vec<LeftOut>, Vec<Fault>> {
    let layers = layers_of(None, (language, shipped), &mut Vec::new())?;
    Ok(layers.left_out_without_the_scheme_files(&lines.judged(shipped)))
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
