use crate::evaluation::{Called, Doing, Evaluation, Guarded, Pending};
use crate::failure::{Caller, Cause, Failure, Fault, Kind};
use crate::memory::Memory;
use crate::names::as_told;
use crate::place::Span;
use crate::program::Definition;
use crate::store::{Raised, Waiting};
use crate::value::{Spot, Value};
use crate::writing::{Bounds, Passed};

const MOST_CALLERS: usize = 8;
const DEEPEST_IN_AN_ERROR: usize = 64;
const MOST_BYTES_IN_AN_ERROR: usize = 65_536;
const SLOT_OF_THE_ERROR: usize = 1;

struct Carried {
    message: String,
    found: String,
}

fn what_is_carried_passes(passed: Passed) -> Fault {
    let (limit, found) = match passed {
        Passed::Bytes => ("64 KiB", "more"),
        Passed::Nesting => ("64 lists inside each other", "a deeper value"),
    };
    Fault::new(
        Kind::Value,
        format!("what an error carries passes the limit of {limit}"),
    )
    .expecting(format!("at most {limit}"))
    .finding(found)
}

impl Memory {
    fn carried(&self, value: Value, bytes: usize) -> Result<String, Fault> {
        let bounds = Bounds {
            bytes: bytes.min(MOST_BYTES_IN_AN_ERROR),
            nesting: DEEPEST_IN_AN_ERROR,
        };
        let written = self.written(value, bounds)?;
        written.passed.map_or(Ok(written.text), |passed| {
            Err(what_is_carried_passes(passed))
        })
    }

    fn carried_by(&self, raised: &Raised) -> Result<Carried, Fault> {
        match raised.cause {
            Cause::Language => Ok(Carried {
                message: raised.message.clone(),
                found: raised.found.clone(),
            }),
            Cause::Raise { value } => Ok(Carried {
                message: "a value was raised".to_owned(),
                found: self.carried(value, MOST_BYTES_IN_AN_ERROR)?,
            }),
            Cause::Error {
                message_and_irritants,
            } => self.carried_by_an_error(message_and_irritants),
        }
    }

    fn carried_by_an_error(&self, message_and_irritants: Value) -> Result<Carried, Fault> {
        let mut message = String::new();
        let mut found = String::new();
        let mut rest = message_and_irritants;
        let mut is_the_message = true;
        while let Value::Pair(spot) = rest {
            let pair = self.pair(spot)?;
            rest = pair.rest;
            if is_the_message && let Value::Text(text) = pair.first {
                let text = self.text(text)?;
                if text.len() > MOST_BYTES_IN_AN_ERROR {
                    return Err(what_is_carried_passes(Passed::Bytes));
                }
                text.clone_into(&mut message);
            } else {
                if !found.is_empty() {
                    found.push(' ');
                }
                let left = MOST_BYTES_IN_AN_ERROR.saturating_sub(message.len() + found.len());
                found.push_str(&self.carried(pair.first, left)?);
            }
            is_the_message = false;
        }
        Ok(Carried { message, found })
    }
}

impl Evaluation {
    pub(super) fn read_too_early(&self, definition: Definition) -> Fault {
        let word = self.memory.word(definition.name).map_or_default(as_told);
        let place = self.program.place(definition.span);
        Fault::new(
            Kind::NotYetDefined,
            format!("`{word}` is read before its definition at {place} was evaluated"),
        )
        .expecting(format!("the definition at {place} before this place"))
        .finding("a name without a value")
    }

    pub(super) fn name_of_a_lambda(&self, lambda: usize) -> &str {
        self.program
            .lambda(lambda)
            .ok()
            .and_then(|lambda| lambda.name)
            .and_then(|name| self.memory.word(name).ok())
            .unwrap_or("lambda")
    }

    fn callers(&self) -> Vec<Waiting> {
        let waiting = self
            .pending
            .iter()
            .rev()
            .filter_map(|pending| match pending {
                Pending::Return { call, .. } => *call,
                Pending::Walk(walk) => walk.call,
                Pending::Sort(sorting) => sorting.call,
                Pending::Restore { .. }
                | Pending::Rest(_)
                | Pending::Choose { .. }
                | Pending::And(_)
                | Pending::Or(_)
                | Pending::Arguments { .. }
                | Pending::Bind { .. }
                | Pending::Set { .. }
                | Pending::Define { .. }
                | Pending::Guard(_) => None,
            });
        self.call
            .into_iter()
            .chain(waiting)
            .take(MOST_CALLERS)
            .map(|Called { lambda, node }| Waiting {
                lambda,
                span: self.program.span(node),
            })
            .collect()
    }

    pub(super) fn fail(&mut self, fault: Fault) -> Doing {
        let span = fault
            .argument
            .and_then(|argument| self.span_of_an_argument(argument))
            .unwrap_or_else(|| self.program.span(self.at));
        self.fail_at(fault, span)
    }

    pub(super) fn fail_at(&mut self, fault: Fault, span: Span) -> Doing {
        let raised = Raised {
            kind: fault.kind,
            message: fault.message,
            expected: fault.expected,
            found: fault.found,
            cause: fault.cause,
            span,
            calls: self.callers(),
        };
        self.unwind(raised)
    }

    pub(super) fn raise_what_was_caught(&mut self) -> Result<Doing, Fault> {
        let frame = self.memory.frame_above(self.frame, 0)?;
        let caught = self.memory.slot(frame, SLOT_OF_THE_ERROR)?;
        if let Some(Value::Failure(spot)) = caught {
            Ok(Doing::RaiseAgain(spot))
        } else {
            Err(Fault::internal("an error that was caught"))
        }
    }

    pub(super) fn raise_again(&mut self, spot: Spot) -> Result<Doing, Fault> {
        let bytes = self.memory.raised(spot)?.bytes_of_its_text();
        self.memory.budget.step_for_text(bytes)?;
        let raised = self.memory.raised(spot)?.clone();
        Ok(self.unwind(raised))
    }

    fn unwind(&mut self, raised: Raised) -> Doing {
        if !raised.kind.ends_the_evaluation() {
            while let Some(pending) = self.pending.pop() {
                if let Pending::Guard(guarded) = pending {
                    return match self.handle(*guarded, raised) {
                        Ok(doing) => doing,
                        Err(fault) => self.fail(fault),
                    };
                }
            }
        }
        Doing::End(Err(self.failure(raised)))
    }

    fn handle(&mut self, guarded: Guarded, raised: Raised) -> Result<Doing, Fault> {
        self.frame = guarded.frame;
        self.call = guarded.call;
        self.values.truncate(guarded.values);
        self.memory.budget.return_to(guarded.depth);
        let cause = raised.cause;
        let failure = self.memory.make_failure(raised)?;
        let caught = if let Cause::Raise { value } = cause {
            value
        } else {
            failure
        };
        let frame = self.memory.frame_with(self.frame, &[caught, failure])?;
        self.move_into(frame);
        Ok(Doing::Evaluate(guarded.handler))
    }

    fn failure(&self, raised: Raised) -> Failure {
        let place = self.program.place(raised.span);
        let calls = raised
            .calls
            .iter()
            .map(|waiting| Caller {
                name: self.name_of_a_lambda(waiting.lambda).to_owned(),
                place: self.program.place(waiting.span),
            })
            .collect();
        match self.memory.carried_by(&raised) {
            Ok(Carried { message, found }) => Failure {
                kind: raised.kind,
                place,
                first_set_at: None,
                message,
                expected: raised.expected,
                found,
                nearest: None,
                calls,
            },
            Err(fault) => Failure {
                kind: fault.kind,
                place,
                first_set_at: None,
                message: fault.message,
                expected: fault.expected,
                found: fault.found,
                nearest: None,
                calls,
            },
        }
    }
}
