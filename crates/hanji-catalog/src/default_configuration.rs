use std::fmt;

use hanji_app::configuration::declared_example::{DeclaredExample, Shows};
use hanji_app::configuration::drawing;
use hanji_app::configuration::examples::KindOfExample;
use hanji_app::configuration::layers::Layers;
use hanji_app::configuration::loaded::layers_of;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::offers;
use hanji_app::configuration::shipped::Shipped;
use hanji_lisp::{Configuration, NotALanguage};

pub(crate) const FILE_OF_THE_TOKENS: &str = "tokens.scm";

#[derive(Debug)]
pub enum NotLoaded {
    NoLanguage(NotALanguage),
    Fails(Vec<drawing::Fault>),
}

impl fmt::Display for NotLoaded {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the default configuration does not load")?;
        match self {
            Self::NoLanguage(cause) => write!(formatter, ": {cause}"),
            Self::Fails(faults) => faults.iter().try_for_each(|fault| {
                let failure = &fault.failure;
                write!(formatter, ": {}: {}", failure.place, failure.message)
            }),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DefaultPart {
    pub name: PartName,
    pub functions: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DefaultExample {
    pub name: String,
    pub kind: KindOfExample,
    pub calls: Vec<String>,
}

#[derive(Debug)]
pub struct DefaultConfiguration {
    pub names: Vec<String>,
    pub tokens: Vec<String>,
    pub parts: Vec<DefaultPart>,
    pub examples: Vec<DefaultExample>,
    pub layers: Layers,
}

fn tokens_of(configuration: &Configuration) -> Vec<String> {
    let mut tokens = Vec::new();
    for table in configuration.tables_defined_in(FILE_OF_THE_TOKENS) {
        for key in table.keys {
            let token = key.trim_start_matches(':').to_owned();
            if !tokens.contains(&token) {
                tokens.push(token);
            }
        }
    }
    tokens
}

fn example_in(configuration: &Configuration, declared: &DeclaredExample) -> DefaultExample {
    DefaultExample {
        name: declared.name.clone(),
        kind: match &declared.shows {
            Shows::Node { .. } => KindOfExample::Node,
            Shows::Window(_) => KindOfExample::Window,
        },
        calls: configuration.defined_functions_called_in(declared.span),
    }
}

impl DefaultConfiguration {
    pub fn of(shipped: &Shipped) -> Result<Self, NotLoaded> {
        let language = offers::language().map_err(NotLoaded::NoLanguage)?;
        let layers =
            layers_of(None, (&language, shipped), &mut Vec::new()).map_err(NotLoaded::Fails)?;
        let configuration = &layers.default.configuration;
        let definitions = &layers.default.definitions;
        let parts = definitions.parts.iter();
        let examples = definitions.examples.iter();
        Ok(Self {
            names: configuration.defined_names(),
            tokens: tokens_of(configuration),
            parts: parts
                .map(|(name, defined)| DefaultPart {
                    name: *name,
                    functions: configuration.names_of(defined.function),
                })
                .collect(),
            examples: examples
                .map(|declared| example_in(configuration, declared))
                .collect(),
            layers,
        })
    }

    #[must_use]
    pub fn example(&self, name: &str) -> Option<&DefaultExample> {
        self.examples.iter().find(|example| example.name == name)
    }
}
