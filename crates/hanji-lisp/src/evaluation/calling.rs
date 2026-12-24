use crate::evaluation::{Called, Doing, Evaluation, Pending};
use crate::failure::{Cause, Fault, Kind};
use crate::names::as_told;
use crate::natives::arguments::value_at;
use crate::natives::{Control, Native};
use crate::value::{Spot, Value};

pub fn check_the_count(
    name: impl FnOnce() -> String,
    (least, most): (usize, Option<usize>),
    found: usize,
) -> Result<(), Fault> {
    if found >= least && most.is_none_or(|most| found <= most) {
        return Ok(());
    }
    let expected = match most {
        Some(most) if most == least => least.to_string(),
        Some(most) => format!("{least} to {most}"),
        None => format!("at least {least}"),
    };
    let name = name();
    Err(Fault::new(
        Kind::Arguments,
        format!("`{name}` got another count of arguments: {expected} expected, {found} found"),
    )
    .expecting(format!("{expected} arguments"))
    .finding(format!("{found} arguments")))
}

impl Evaluation {
    pub(super) fn apply(&mut self, function: Value, arguments: Vec<Value>) -> Result<Doing, Fault> {
        self.memory.budget.step(1)?;
        if let Value::Closure(spot) = function {
            return self.call_a_closure(spot, arguments);
        }
        if let Value::Offered(index) = function {
            return self.ask(index, &arguments);
        }
        let Value::Native(index) = function else {
            return Err(Fault::new(Kind::Type, "what is called is no function")
                .expecting("a function in the first place")
                .finding(self.memory.described(function)?));
        };
        let counted = self.memory.language.native(index)?;
        check_the_count(
            || self.memory.language.name_of_a_native(index),
            (counted.least, counted.most),
            arguments.len(),
        )?;
        match counted.native {
            Native::Walking(walking) => self.begin_to_walk(walking, &arguments),
            Native::Control(Control::Sort) => self.begin_to_sort(&arguments),
            Native::Control(Control::Apply) => self.apply_to_a_list(&arguments),
            Native::Control(Control::Error) => self.raise_an_error(&arguments),
            Native::Control(Control::Raise) => {
                let value = value_at(&arguments, 0)?;
                if let Value::Failure(spot) = value {
                    Ok(Doing::RaiseAgain(spot))
                } else {
                    Err(Fault::raised(Cause::Raise { value }))
                }
            }
            native @ (Native::Numeric(_)
            | Native::Likeness(_)
            | Native::Listing(_)
            | Native::Textual(_)
            | Native::Tabular(_)
            | Native::Failing(_)) => self.memory.call(native, &arguments).map(Doing::Give),
        }
    }

    fn call_a_closure(&mut self, spot: Spot, mut arguments: Vec<Value>) -> Result<Doing, Fault> {
        let closure = self.memory.closure(spot)?;
        let lambda = self.program.lambda(closure.lambda)?;
        let most = (!lambda.has_a_rest).then_some(lambda.needed);
        check_the_count(
            || as_told(self.name_of_a_lambda(closure.lambda)),
            (lambda.needed, most),
            arguments.len(),
        )?;
        if lambda.has_a_rest {
            let rest = arguments.split_off(lambda.needed);
            self.memory.budget.step(rest.len())?;
            arguments.push(self.memory.list(&rest)?);
        }
        let frame = self.memory.frame_with(closure.frame, &arguments)?;
        self.wait_for_a_call()?;
        self.call = Some(Called {
            lambda: closure.lambda,
            node: self.at,
        });
        self.frame = Some(frame);
        Ok(Doing::Evaluate(lambda.body))
    }

    pub(super) fn wait_for_a_call(&mut self) -> Result<(), Fault> {
        let is_the_last_call = matches!(
            self.pending.last(),
            None | Some(Pending::Return { .. } | Pending::Walk(_) | Pending::Sort(_))
        );
        if is_the_last_call {
            return Ok(());
        }
        self.enter_a_call()?;
        let restored = self
            .pending
            .pop_if(|pending| matches!(pending, Pending::Restore { .. }));
        let frame = if let Some(Pending::Restore { frame }) = restored {
            frame
        } else {
            self.frame
        };
        self.pending.push(Pending::Return {
            frame,
            call: self.call.take(),
        });
        Ok(())
    }

    pub(super) fn enter_a_call(&mut self) -> Result<(), Fault> {
        self.memory.budget.enter()?;
        self.memory.budget.take(size_of::<Pending>())
    }

    fn apply_to_a_list(&mut self, arguments: &[Value]) -> Result<Doing, Fault> {
        let function = value_at(arguments, 0)?;
        let last = arguments.len() - 1;
        let items = self.memory.list_at(arguments, last)?;
        let mut all = arguments.get(1..last).unwrap_or_default().to_vec();
        all.extend(items);
        self.is_called_directly = false;
        self.apply(function, all)
    }

    fn raise_an_error(&mut self, arguments: &[Value]) -> Result<Doing, Fault> {
        self.memory.text_at(arguments, 0)?;
        self.memory.budget.step(arguments.len())?;
        let message_and_irritants = self.memory.list(arguments)?;
        Err(Fault::raised(Cause::Error {
            message_and_irritants,
        }))
    }
}
