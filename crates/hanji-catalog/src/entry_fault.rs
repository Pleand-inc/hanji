use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    Function,
    Example,
    Token,
}

impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Function => "function",
            Self::Example => "example",
            Self::Token => "token",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Misnamed {
    OfAnotherList,
    OfNoEntry,
    NoMeaning,
    Proposed,
    HoldsTheEntry,
}

impl fmt::Display for Misnamed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::OfAnotherList => "a number of another list",
            Self::OfNoEntry => "the number of no entry",
            Self::NoMeaning => "no rule about a meaning",
            Self::Proposed => "proposed, while the entry is ready",
            Self::HoldsTheEntry => "the entry itself or holds it",
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TakenInASlot {
    pub slot: String,
    pub component: String,
    pub meaning: String,
}

impl fmt::Display for TakenInASlot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            slot,
            component,
            meaning,
        } = self;
        write!(
            formatter,
            "the slot `{slot}` holds {component}, which takes {meaning}"
        )
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum EntryFault {
    KeyMissing(String),
    KeyUnknown(String),
    ValueUnfit(String),
    NumberUnfit,
    NameUnfit(String),
    KoreanNameUnfit(String),
    ReadyWithout(Code),
    ProposedWith(Code),
    Names {
        key: String,
        number: String,
        fault: Misnamed,
    },
    TextWithoutALetter(String),
    PointToNoEntry(String),
    NumberWithoutAPoint(String),
    NumberInTheUse(String),
    FaceWithoutASentence(String),
    FunctionNotDefined(String),
    ExampleNotDeclared(String),
    ExampleOfAnotherKind(String),
    ExampleWithoutACall {
        example: String,
        function: String,
    },
    ExampleOutOfOrder(String),
    MeaningNotAllowed(TakenInASlot),
    MeaningNotTaken(TakenInASlot),
    NoSuchToken,
    CriterionUnfit(String),
}

impl fmt::Display for EntryFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyMissing(key) => write!(formatter, "the key `{key}` is missing"),
            Self::KeyUnknown(key) => write!(formatter, "it holds no key `{key}`"),
            Self::ValueUnfit(key) => write!(formatter, "the value of `{key}` does not fit"),
            Self::NumberUnfit => formatter.write_str("its number is none of its list"),
            Self::NameUnfit(name) => write!(formatter, "`{name}` is no English name"),
            Self::KoreanNameUnfit(name) => write!(formatter, "`{name}` is no Korean name"),
            Self::ReadyWithout(code) => write!(formatter, "it is ready and has no {code}"),
            Self::ProposedWith(code) => write!(formatter, "it is proposed and names its {code}"),
            Self::Names { key, number, fault } => {
                write!(formatter, "`{key}` names {number}, which is {fault}")
            }
            Self::TextWithoutALetter(key) => write!(formatter, "`{key}` says nothing"),
            Self::PointToNoEntry(number) => {
                write!(
                    formatter,
                    "a sentence points to {number}, which is no entry"
                )
            }
            Self::NumberWithoutAPoint(number) => {
                write!(formatter, "a sentence speaks of {number} without a point")
            }
            Self::NumberInTheUse(number) => write!(formatter, "`use` speaks of {number}"),
            Self::FaceWithoutASentence(key) => write!(formatter, "`{key}` has no sentence"),
            Self::FunctionNotDefined(function) => {
                write!(formatter, "the function `{function}` is not defined")
            }
            Self::ExampleNotDeclared(example) => {
                write!(formatter, "the example `{example}` is not declared")
            }
            Self::ExampleOfAnotherKind(example) => {
                write!(formatter, "`{example}` is an example of another kind")
            }
            Self::ExampleWithoutACall { example, function } => {
                write!(formatter, "`{example}` does not call `{function}`")
            }
            Self::ExampleOutOfOrder(example) => {
                write!(
                    formatter,
                    "`{example}` does not stand in the order of the declaration"
                )
            }
            Self::MeaningNotAllowed(taken) => {
                write!(formatter, "{taken}, which the slot does not allow")
            }
            Self::MeaningNotTaken(taken) => {
                write!(formatter, "{taken}, which the entry does not take")
            }
            Self::NoSuchToken => formatter.write_str("`tokens.scm` holds no such token"),
            Self::CriterionUnfit(criterion) => {
                write!(formatter, "WCAG 2.2 has no criterion `{criterion}`")
            }
        }
    }
}
