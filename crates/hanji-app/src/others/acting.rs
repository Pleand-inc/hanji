use std::fmt;
use std::time::{Duration, Instant};

use hanji_holder::enclave::{self, Question};
use hanji_protocol::trust::{ActNumber as ToldNumber, ActRefusal, AnswerToAnAct, FromApp};
use hanji_system::{Aside, Interests, Standing};
use hanji_trust::bytes::Unreadable;
use hanji_trust::{
    Act, ActNumber, Body, Draft, GroupId, Narrowing, Signature, SignedAct, Widening,
};

use crate::others::signer::{Signed, Signer};

const LONGEST_WAIT_FOR_AN_ANSWER: Duration = Duration::from_secs(10);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Signing {
    State(GroupId, Box<Body>),
    Widen(Widening),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ActToDo {
    Sign { what: Signing, question: String },
    Narrow(Narrowing),
}

#[derive(Debug)]
pub enum NotDone {
    Refused(ActRefusal),
    NotAnswered,
    NotConfirmed,
    NotSigned(enclave::Failure),
    NotStarted(hanji_system::Failure),
    NotWritten(Unreadable),
}

impl fmt::Display for NotDone {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => write!(formatter, "the holder refused an act: {refusal}"),
            Self::NotAnswered => formatter.write_str("the holder did not answer an act"),
            Self::NotConfirmed => formatter.write_str("nobody confirmed the question"),
            Self::NotSigned(cause) => write!(formatter, "an act was not signed: {cause}"),
            Self::NotStarted(cause) => write!(formatter, "the signing was not started: {cause}"),
            Self::NotWritten(cause) => write!(formatter, "an act was not written: {cause}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Done {
    AndSaved,
    AndNotSaved,
}

pub type Result = std::result::Result<Done, NotDone>;

#[derive(Debug)]
enum Unsigned {
    Draft(Box<Draft>),
    Widening(Widening, ActNumber),
}

impl Unsigned {
    fn text(&self) -> std::result::Result<Vec<u8>, Unreadable> {
        match self {
            Self::Draft(draft) => draft.text(),
            Self::Widening(widening, number) => Ok(widening.text(*number)),
        }
    }

    fn signed_with(self, signature: Signature) -> std::result::Result<Act, Unreadable> {
        match self {
            Self::Draft(draft) => Ok(Act::State(Box::new(draft.signed_with(&signature)?))),
            Self::Widening(widening, number) => Ok(Act::Widen(SignedAct {
                widening,
                number,
                signature,
            })),
        }
    }
}

#[derive(Debug)]
enum Stage {
    Rests,
    WaitsForANumber {
        what: Signing,
        question: String,
    },
    AsksThePerson {
        unsigned: Unsigned,
        question: String,
        signature_to_come: Aside<Signed>,
    },
    WaitsForTheAnswer,
}

#[derive(Debug)]
pub struct Acting {
    stage: Stage,
    gives_up_at: Option<Instant>,
}

impl Default for Acting {
    fn default() -> Self {
        Self {
            stage: Stage::Rests,
            gives_up_at: None,
        }
    }
}

impl Acting {
    #[must_use]
    pub fn is_at_work(&self) -> bool {
        !matches!(self.stage, Stage::Rests)
    }

    #[must_use]
    pub fn waits_for_the_answer(&self) -> bool {
        matches!(self.stage, Stage::WaitsForTheAnswer)
    }

    #[must_use]
    pub fn question_to_the_person(&self) -> Option<&str> {
        match &self.stage {
            Stage::AsksThePerson { question, .. } => Some(question),
            Stage::Rests | Stage::WaitsForANumber { .. } | Stage::WaitsForTheAnswer => None,
        }
    }

    pub fn begin(&mut self, act: ActToDo, now: Instant) -> FromApp {
        self.gives_up_at = Some(now + LONGEST_WAIT_FOR_AN_ANSWER);
        match act {
            ActToDo::Sign { what, question } => {
                self.stage = Stage::WaitsForANumber { what, question };
                FromApp::RequestForANumber
            }
            ActToDo::Narrow(narrowing) => {
                self.stage = Stage::WaitsForTheAnswer;
                FromApp::Act(Act::Narrow(narrowing).to_bytes())
            }
        }
    }

    fn rest(&mut self) {
        *self = Self::default();
    }

    pub fn take_the_number(
        &mut self,
        number: ToldNumber,
        (signer, seconds): (&Signer, u64),
    ) -> Option<Result> {
        let stage = std::mem::replace(&mut self.stage, Stage::Rests);
        let Stage::WaitsForANumber { what, question } = stage else {
            self.stage = stage;
            return None;
        };
        self.gives_up_at = None;
        let number = ActNumber::from_bytes(number.0);
        let unsigned = match what {
            Signing::State(group, body) => Unsigned::Draft(Box::new(Draft {
                group,
                signer: signer.device(),
                signed_at: seconds,
                number,
                body: *body,
            })),
            Signing::Widen(widening) => Unsigned::Widening(widening, number),
        };
        let message = match unsigned.text() {
            Ok(message) => message,
            Err(cause) => return Some(Err(NotDone::NotWritten(cause))),
        };
        let asked = Question {
            reason: question.clone(),
            message,
        };
        match signer.sign_after_asking(asked) {
            Ok(signature_to_come) => {
                self.stage = Stage::AsksThePerson {
                    unsigned,
                    question,
                    signature_to_come,
                };
                None
            }
            Err(cause) => Some(Err(NotDone::NotStarted(cause))),
        }
    }

    pub fn take_the_answer(&mut self, answer: AnswerToAnAct) -> Option<Result> {
        if !matches!(self.stage, Stage::WaitsForTheAnswer) {
            return None;
        }
        self.rest();
        Some(match answer {
            AnswerToAnAct::Accepted => Ok(Done::AndSaved),
            AnswerToAnAct::AcceptedAndNotSaved => Ok(Done::AndNotSaved),
            AnswerToAnAct::Refused(refusal) => Err(NotDone::Refused(refusal)),
        })
    }

    pub fn the_holder_is_lost(&mut self) -> Option<Result> {
        match self.stage {
            Stage::Rests | Stage::AsksThePerson { .. } => None,
            Stage::WaitsForANumber { .. } | Stage::WaitsForTheAnswer => {
                self.rest();
                Some(Err(NotDone::NotAnswered))
            }
        }
    }

    pub fn advance(&mut self, now: Instant) -> Option<std::result::Result<FromApp, NotDone>> {
        if self.gives_up_at.is_some_and(|until| now >= until) {
            self.rest();
            return Some(Err(NotDone::NotAnswered));
        }
        let Stage::AsksThePerson {
            signature_to_come, ..
        } = &self.stage
        else {
            return None;
        };
        let signature = match signature_to_come.standing() {
            Standing::Working => return None,
            Standing::Done(Ok(signature)) => signature,
            Standing::Done(Err(enclave::Failure::NotConfirmed(_))) | Standing::Lost => {
                self.rest();
                return Some(Err(NotDone::NotConfirmed));
            }
            Standing::Done(Err(cause)) => {
                self.rest();
                return Some(Err(NotDone::NotSigned(cause)));
            }
        };
        let Stage::AsksThePerson { unsigned, .. } =
            std::mem::replace(&mut self.stage, Stage::Rests)
        else {
            return None;
        };
        match unsigned.signed_with(signature) {
            Ok(act) => {
                self.stage = Stage::WaitsForTheAnswer;
                self.gives_up_at = Some(now + LONGEST_WAIT_FOR_AN_ANSWER);
                Some(Ok(FromApp::Act(act.to_bytes())))
            }
            Err(cause) => Some(Err(NotDone::NotWritten(cause))),
        }
    }

    pub fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        if let Stage::AsksThePerson {
            signature_to_come, ..
        } = &self.stage
        {
            interests.wait_to_read(signature_to_come);
        }
        interests
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.gives_up_at
    }
}
