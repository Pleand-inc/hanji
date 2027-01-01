use std::fmt;

use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::Appearance;

use crate::appearances::told;
use crate::entry::Entry;
use crate::property::Property;

#[derive(Clone, PartialEq, Debug)]
pub enum ComponentFault {
    NoTokenOfItsExamples {
        entry: Entry,
        token: String,
    },
    TokenNotNamed {
        entry: Entry,
        token: String,
    },
    ToldByColorsAlone {
        examples: [String; 2],
        appearance: Appearance,
    },
    TargetTooSmall {
        example: String,
        command: String,
        size: Size,
    },
    TargetWithoutAName {
        example: String,
        command: String,
    },
    TargetWithoutABackground {
        example: String,
        command: String,
        property: Property,
    },
    AnotherInTheSlot {
        examples: [String; 2],
        appearance: Appearance,
        property: Option<Property>,
    },
    FurtherOneOfAnotherSize {
        example: String,
        appearance: Appearance,
        property: Property,
    },
    SlotWithoutAPair {
        entry: Entry,
        slot: String,
    },
}

impl fmt::Display for ComponentFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTokenOfItsExamples { entry, token } => {
                write!(
                    formatter,
                    "{entry}: it names {token}, which changes none of its examples"
                )
            }
            Self::TokenNotNamed { entry, token } => {
                write!(
                    formatter,
                    "{entry}: it does not name {token}, which changes one of its examples"
                )
            }
            Self::ToldByColorsAlone {
                examples: [one, other],
                appearance,
            } => write!(
                formatter,
                "`{one}` and `{other}` differ in no more than colours in the {} appearance",
                told(*appearance)
            ),
            Self::TargetTooSmall {
                example,
                command,
                size: Size { width, height },
            } => write!(
                formatter,
                "the target of `{command}` in `{example}` is {width} by {height}"
            ),
            Self::TargetWithoutAName { example, command } => {
                write!(
                    formatter,
                    "the target of `{command}` in `{example}` has no name"
                )
            }
            Self::TargetWithoutABackground {
                example,
                command,
                property,
            } => write!(
                formatter,
                "the target of `{command}` in `{example}` has no {property}"
            ),
            Self::AnotherInTheSlot {
                examples: [one, other],
                appearance,
                property,
            } => {
                let appearance = told(*appearance);
                write!(
                    formatter,
                    "`{one}` draws another component than `{other}` in the {appearance} appearance"
                )?;
                match property {
                    Some(property) => write!(formatter, ": {property} differs"),
                    None => formatter.write_str(": one of them has no such node"),
                }
            }
            Self::FurtherOneOfAnotherSize {
                example,
                appearance,
                property,
            } => write!(
                formatter,
                "`{example}` draws a component again with another size in the {} appearance: \
                 {property} differs",
                told(*appearance)
            ),
            Self::SlotWithoutAPair { entry, slot } => {
                write!(
                    formatter,
                    "{entry}: no example is compared for the slot `{slot}`"
                )
            }
        }
    }
}
