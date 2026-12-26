use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};

use hanji_configuration::drawing::Fault;
use hanji_configuration::layers::Layers;
use hanji_configuration::loaded::{fault_with_its_line, layers_of};
use hanji_configuration::offers;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};

const COMMAND_THAT_NO_DRAWING_SHOWS: &str = "claude";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Drawing {
    pub name: String,
    pub light: String,
    pub dark: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NotDrawn {
    AnotherLength { names: usize, texts: usize },
    NameTwice(String),
    NoLanguage(String),
    Faults(Vec<String>),
}

impl Display for NotDrawn {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::AnotherLength { names, texts } => write!(
                out,
                "the lists differ in their length: {names} names and {texts} texts"
            ),
            Self::NameTwice(name) => write!(out, "the name {name} stands in the list twice"),
            Self::NoLanguage(cause) => {
                write!(out, "the language of the configuration is wrong: {cause}")
            }
            Self::Faults(lines) => out.write_str(&lines.join("\n")),
        }
    }
}

fn shipped_with(names: Vec<String>, texts: Vec<String>) -> Result<Shipped, NotDrawn> {
    if names.len() != texts.len() {
        return Err(NotDrawn::AnotherLength {
            names: names.len(),
            texts: texts.len(),
        });
    }
    let mut seen = BTreeSet::new();
    if let Some(name) = names.iter().find(|name| !seen.insert(*name)) {
        return Err(NotDrawn::NameTwice(name.clone()));
    }
    let command = vec![COMMAND_THAT_NO_DRAWING_SHOWS.to_owned()];
    let files = names.into_iter().zip(texts);
    Ok(Shipped {
        files: files
            .map(|(name, text)| SourceFile { name, text })
            .collect(),
        claude: ClaudeCommands {
            start: command.clone(),
            resume: command,
        },
    })
}

fn told(faults: &[Fault], shipped: &Shipped) -> NotDrawn {
    let faults = faults.iter();
    NotDrawn::Faults(
        faults
            .map(|fault| fault_with_its_line(fault, (&[], shipped)))
            .collect(),
    )
}

fn drawing_of(layers: &mut Layers, name: &str) -> Option<Result<Drawing, Box<Fault>>> {
    let mut drawn_in = |appearance| layers.draw_the_example((name, appearance), &mut Vec::new());
    let light = drawn_in(Appearance::Light)?;
    let dark = drawn_in(Appearance::Dark)?;
    Some(light.and_then(|light| {
        Ok(Drawing {
            name: name.to_owned(),
            light: light.to_string(),
            dark: dark?.to_string(),
        })
    }))
}

pub fn drawings(names: Vec<String>, texts: Vec<String>) -> Result<Vec<Drawing>, NotDrawn> {
    let shipped = shipped_with(names, texts)?;
    let language = offers::language().map_err(|cause| NotDrawn::NoLanguage(cause.to_string()))?;
    let mut layers = layers_of(None, (&language, &shipped), &mut Vec::new())
        .map_err(|faults| told(&faults, &shipped))?;
    let examples = layers.examples().into_iter();
    examples
        .filter_map(|example| drawing_of(&mut layers, &example.name))
        .collect::<Result<Vec<Drawing>, Box<Fault>>>()
        .map_err(|fault| told(&[*fault], &shipped))
}
