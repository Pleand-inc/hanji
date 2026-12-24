use hanji_protocol::answer::{Answer, Outcome, Refusal};
use hanji_protocol::numbers::{RequestNumber, TerminalNumber};

use crate::programs::StartRequest;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ConnectionNumber(pub u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sent<Message> {
    pub by: ConnectionNumber,
    pub message: Message,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Asker {
    pub by: ConnectionNumber,
    pub request: RequestNumber,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Answered {
    pub to: ConnectionNumber,
    pub answer: Answer,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Act {
    Start(StartRequest),
    Close(TerminalNumber),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Saving {
    BeforeTheAnswers,
    WithinASecond,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Reaction {
    pub acts: Vec<Act>,
    pub list_changed: bool,
    pub terminals_changed: Vec<TerminalNumber>,
    pub saving: Option<Saving>,
    pub answers: Vec<Answered>,
}

impl Reaction {
    pub(super) fn refusing(asker: Asker, refusal: Refusal) -> Self {
        Self::default().answering(&[asker], &Outcome::Refused(refusal))
    }

    pub(super) fn answering(mut self, askers: &[Asker], outcome: &Outcome) -> Self {
        self.answers.extend(askers.iter().map(|asker| Answered {
            to: asker.by,
            answer: Answer {
                request: asker.request,
                outcome: outcome.clone(),
            },
        }));
        self
    }

    pub(super) fn answering_the_result(asker: Asker, result: Result<Self, Refusal>) -> Self {
        match result {
            Ok(reaction) => reaction.answering(&[asker], &Outcome::Accepted),
            Err(refusal) => Self::refusing(asker, refusal),
        }
    }
}
