use std::fmt::{self, Display, Formatter};
use std::path::Path;

use hanji_lisp::Language;

use crate::configuration::check::APPEARANCES;
use crate::configuration::document::Document;
use crate::configuration::drawing::Fault;
use crate::configuration::folder::Folder;
use crate::configuration::layers::Layers;
use crate::configuration::layout::{LinesOfOnePoint, Scrolls};
use crate::configuration::loaded::{fault_with_its_line, layers_of};
use crate::configuration::loading::Said;
use crate::configuration::names::nearest_however_far;
use crate::configuration::output::{IT_DID_NOT_WORK, Output};
use crate::configuration::shipped::Shipped;
use crate::pipe::told::Appearance;

const APPEARANCE: &str = "--appearance";
const LIST: &str = "--list";
const USAGE: &str =
    "hanji draw [--appearance light|dark] <name> [folder], or hanji draw --list [folder]";

#[derive(Clone, PartialEq, Eq, Debug)]
enum WrongCall {
    WithoutAName,
    WithoutAnAppearance,
    AnotherAppearance(String),
    OneWordTooMany(String),
    UnknownOption(String),
}

impl Display for WrongCall {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::WithoutAName => out.write_str("the name of an example is needed"),
            Self::WithoutAnAppearance => {
                write!(out, "`{APPEARANCE}` is followed by light or dark")
            }
            Self::AnotherAppearance(word) => {
                write!(out, "`{APPEARANCE}` takes light or dark, not `{word}`")
            }
            Self::OneWordTooMany(word) => write!(out, "`{word}` is one word too many"),
            Self::UnknownOption(word) => write!(out, "`{word}` is no option"),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Wanted {
    TheList,
    TheExample {
        name: String,
        appearance: Option<Appearance>,
    },
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum NotDrawn {
    Faults(Vec<Fault>),
    NoSuchExample {
        name: String,
        nearest: Option<String>,
    },
}

impl NotDrawn {
    fn told(self, sources: (&[(String, Vec<u8>)], &Shipped)) -> Vec<String> {
        match self {
            Self::Faults(faults) => {
                let faults = faults.iter();
                faults
                    .map(|fault| fault_with_its_line(fault, sources))
                    .collect()
            }
            Self::NoSuchExample { name, nearest } => {
                let nearest =
                    nearest.map_or_default(|nearest| format!("; the nearest one is `{nearest}`"));
                vec![format!("hanji: no example has the name `{name}`{nearest}")]
            }
        }
    }
}

fn folder_in(words: &[String]) -> Result<Option<&String>, WrongCall> {
    match words {
        [] => Ok(None),
        [folder] => Ok(Some(folder)),
        [_, another, ..] => Err(WrongCall::OneWordTooMany(another.clone())),
    }
}

fn example_in(
    words: &[String],
    appearance: Option<Appearance>,
) -> Result<(Wanted, Option<&String>), WrongCall> {
    let (name, rest) = words.split_first().ok_or(WrongCall::WithoutAName)?;
    if name.starts_with('-') {
        return Err(WrongCall::UnknownOption(name.clone()));
    }
    let name = name.clone();
    Ok((Wanted::TheExample { name, appearance }, folder_in(rest)?))
}

fn wanted_in(arguments: &[String]) -> Result<(Wanted, Option<&String>), WrongCall> {
    match arguments {
        [first, rest @ ..] if first == LIST => Ok((Wanted::TheList, folder_in(rest)?)),
        [first] if first == APPEARANCE => Err(WrongCall::WithoutAnAppearance),
        [first, word, rest @ ..] if first == APPEARANCE => {
            let appearance = APPEARANCES
                .into_iter()
                .find(|(_, known)| known == word)
                .map(|(appearance, _)| appearance)
                .ok_or_else(|| WrongCall::AnotherAppearance(word.clone()))?;
            example_in(rest, Some(appearance))
        }
        words => example_in(words, None),
    }
}

fn document_of(
    layers: &mut Layers,
    (name, appearance): (&str, Option<Appearance>),
    said: &mut Vec<Said>,
) -> Result<Document, NotDrawn> {
    let examples = layers.examples();
    let example = examples.iter().find(|example| example.name == name);
    let appearance = appearance
        .or(example.map(|example| example.appearance))
        .unwrap_or_default();
    let built = layers
        .build_the_example((name, appearance), said)
        .ok_or_else(|| {
            let names: Vec<String> = examples.into_iter().map(|example| example.name).collect();
            NotDrawn::NoSuchExample {
                name: name.to_owned(),
                nearest: nearest_however_far(name, &names),
            }
        })?
        .map_err(|fault| NotDrawn::Faults(vec![*fault]))?;
    let plan = built.plan(LinesOfOnePoint::OF_THE_SYSTEM_FONT_AND_MENLO);
    let described = layers.options.description();
    let colors = described.appearances.of(appearance);
    Ok(Document {
        title: name.to_owned(),
        size: plan.size,
        background: colors.background.opaque(),
        families: described.fonts.families,
        node: plan.drawn_node(&plan.layout(&Scrolls::default()), colors),
    })
}

fn texts_wanted(
    layers: &mut Layers,
    wanted: &Wanted,
    said: &mut Vec<Said>,
) -> Result<Vec<String>, NotDrawn> {
    match wanted {
        Wanted::TheList => {
            let examples = layers.examples().into_iter();
            Ok(examples.map(|example| example.name).collect())
        }
        Wanted::TheExample { name, appearance } => {
            let document = document_of(layers, (name, *appearance), said)?;
            Ok(vec![document.to_string()])
        }
    }
}

fn drawn(folder: &Folder, wanted: &Wanted, known: (&Language, &Shipped)) -> Output {
    let mut output = Output::default();
    let read = folder.read(known.0);
    let files = read.as_ref().map_or_default(|read| read.held.clone());
    if read.is_none() {
        output.complain(&folder.told_without_a_configuration());
    }
    let mut said = Vec::new();
    let texts = layers_of(read, known, &mut said)
        .map_err(NotDrawn::Faults)
        .and_then(|mut layers| texts_wanted(&mut layers, wanted, &mut said));
    for Said { text, place } in said {
        output.complain(&format!("{place}: {text}"));
    }
    match texts {
        Ok(texts) => {
            for text in texts {
                output.print(&text);
            }
        }
        Err(not_drawn) => {
            output.status = IT_DID_NOT_WORK;
            for line in not_drawn.told((&files, known.1)) {
                output.complain(&line);
            }
        }
    }
    output
}

#[must_use]
pub fn draw(arguments: &[String], home: &Path, known: (&Language, &Shipped)) -> Output {
    let (wanted, given) = match wanted_in(arguments) {
        Ok(asked) => asked,
        Err(wrong) => return Output::called_wrongly(&format!("{wrong}; {USAGE}")),
    };
    match Folder::given_or_of_the_user(given, home) {
        Ok(folder) => drawn(&folder, &wanted, known),
        Err(missing) => Output::called_wrongly(&missing.to_string()),
    }
}
