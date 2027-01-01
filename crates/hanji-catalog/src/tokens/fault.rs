use std::fmt;

use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Place;

use crate::appearances::told;
use crate::property::Property;
use crate::tokens::written::TableName;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stray {
    Color(String),
    Number,
    Arithmetic(String),
}

impl fmt::Display for Stray {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Color(color) => write!(formatter, "the colour `{color}`"),
            Self::Number => formatter.write_str("a number"),
            Self::Arithmetic(function) => write!(formatter, "the arithmetic of `{function}`"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum TokenFault {
    TableMissing(TableName),
    OutsideTheTables(Place),
    NotWritten {
        token: String,
        place: Place,
    },
    InAnotherTable {
        token: String,
        place: Place,
    },
    InOneTableOfColors(String),
    OutsideTheFile {
        stray: Stray,
        place: Place,
    },
    NameUnfit(String),
    ChangesNothing(String),
    ChangesAnotherKind {
        token: String,
        example: String,
        appearance: Appearance,
        property: Property,
    },
    FromNoToken {
        example: String,
        appearance: Appearance,
        property: Property,
    },
    StandsOnNothing(String),
    StandsOnNoBackground {
        token: String,
        named: String,
    },
    StandsElsewhere {
        token: String,
        example: String,
        appearance: Appearance,
        background: Option<String>,
    },
    HardToRead {
        token: String,
        background: String,
        appearance: Appearance,
        ratio: f64,
    },
    HardToTellApart {
        tokens: [String; 2],
        appearance: Appearance,
        ratio: f64,
    },
    NotStronger {
        tokens: [String; 2],
        appearance: Appearance,
        ratios: [f64; 2],
    },
}

impl fmt::Display for TokenFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TableMissing(table) => {
                write!(formatter, "`tokens.scm` holds no table `{}`", table.word())
            }
            Self::OutsideTheTables(place) => {
                write!(formatter, "{place}: the form is no table of tokens")
            }
            Self::NotWritten { token, place } => {
                write!(formatter, "{place}: the value of `{token}` is not written")
            }
            Self::InAnotherTable { token, place } => write!(
                formatter,
                "{place}: the value of `{token}` is none of its table"
            ),
            Self::InOneTableOfColors(token) => {
                write!(formatter, "one table of colours alone holds `{token}`")
            }
            Self::OutsideTheFile { stray, place } => {
                write!(formatter, "{place}: {stray} stands outside `tokens.scm`")
            }
            Self::NameUnfit(token) => {
                write!(formatter, "`{token}` is no name of a token of its table")
            }
            Self::ChangesNothing(token) => write!(formatter, "`{token}` changes no example"),
            Self::ChangesAnotherKind {
                token,
                example,
                appearance,
                property,
            } => write!(
                formatter,
                "`{token}` changes {property} in `{example}` in the {} appearance",
                told(*appearance)
            ),
            Self::FromNoToken {
                example,
                appearance,
                property,
            } => write!(
                formatter,
                "a node of `{example}` takes its {property} from no token in the {} appearance",
                told(*appearance)
            ),
            Self::StandsOnNothing(token) => {
                write!(formatter, "`{token}` names no background")
            }
            Self::StandsOnNoBackground { token, named } => {
                write!(
                    formatter,
                    "`{token}` stands on `{named}`, which is no background"
                )
            }
            Self::StandsElsewhere {
                token,
                example,
                appearance,
                background,
            } => write!(
                formatter,
                "`{token}` stands on {} in `{example}` in the {} appearance, and does not name it",
                background.as_ref().map_or_else(
                    || "the colour of no token".to_owned(),
                    |background| format!("`{background}`")
                ),
                told(*appearance)
            ),
            Self::HardToRead {
                token,
                background,
                appearance,
                ratio,
            } => write!(
                formatter,
                "`{token}` on `{background}` has the contrast {ratio} in the {} appearance",
                told(*appearance)
            ),
            Self::HardToTellApart {
                tokens: [one, other],
                appearance,
                ratio,
            } => write!(
                formatter,
                "`{one}` against `{other}` has the contrast {ratio} in the {} appearance",
                told(*appearance)
            ),
            Self::NotStronger {
                tokens: [one, other],
                appearance,
                ratios: [of_the_one, of_the_other],
            } => write!(
                formatter,
                "`{one}` is not stronger than `{other}` in the {} appearance: against the panel \
                 they have the contrasts {of_the_one} and {of_the_other}",
                told(*appearance)
            ),
        }
    }
}
