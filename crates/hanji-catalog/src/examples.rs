use std::fmt;

use hanji_app::configuration::drawing;
use hanji_app::configuration::layout::{LinesOfOnePoint, Plan};
use hanji_app::configuration::shipped::Shipped;
use hanji_app::pipe::told::Appearance;
use hanji_lisp::Failure;

use crate::appearances::{APPEARANCES, told};
use crate::default_configuration::{DefaultConfiguration, NotLoaded};

#[derive(Debug)]
pub enum NotBuilt {
    NotRead(Vec<Failure>),
    NotLoaded(NotLoaded),
    Fails {
        example: String,
        appearance: Appearance,
        fault: Box<drawing::Fault>,
    },
}

impl fmt::Display for NotBuilt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(failures) => {
                formatter.write_str("a file of the default configuration is not read")?;
                let mut failures = failures.iter();
                failures.try_for_each(|failure| write!(formatter, ": {failure}"))
            }
            Self::NotLoaded(cause) => write!(formatter, "{cause}"),
            Self::Fails {
                example,
                appearance,
                fault,
            } => write!(
                formatter,
                "the example `{example}` is not built in the {} appearance: {}",
                told(*appearance),
                fault.failure
            ),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Built {
    pub name: String,
    pub appearance: Appearance,
    pub plan: Plan,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BuiltExamples {
    pub all: Vec<Built>,
}

impl BuiltExamples {
    pub fn of(shipped: &Shipped) -> Result<Self, NotBuilt> {
        let default = DefaultConfiguration::of(shipped).map_err(NotBuilt::NotLoaded)?;
        let mut layers = default.layers;
        let mut all = Vec::new();
        for example in layers.examples() {
            for appearance in APPEARANCES {
                let wanted = (example.name.as_str(), appearance);
                let Some(built) = layers.build_the_example(wanted, &mut Vec::new()) else {
                    continue;
                };
                let built = built.map_err(|fault| NotBuilt::Fails {
                    example: example.name.clone(),
                    appearance,
                    fault,
                })?;
                all.push(Built {
                    name: example.name.clone(),
                    appearance,
                    plan: built.plan(LinesOfOnePoint::OF_THE_SYSTEM_FONT_AND_MENLO),
                });
            }
        }
        Ok(Self { all })
    }

    #[must_use]
    pub fn named(&self, name: &str, appearance: Appearance) -> Option<&Built> {
        let mut all = self.all.iter();
        all.find(|built| built.name == name && built.appearance == appearance)
    }
}
