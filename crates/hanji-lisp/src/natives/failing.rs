use crate::failure::{Cause, Fault};
use crate::memory::Memory;
use crate::natives::Failing;
use crate::natives::arguments::value_at;
use crate::store::Raised;
use crate::value::Value;

impl Memory {
    pub fn call_failing(&mut self, failing: Failing, arguments: &[Value]) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        match failing {
            Failing::IsErrorObject => Ok(Value::Boolean(matches!(value, Value::Failure(_)))),
            Failing::Message => {
                let raised = self.raised_in(value)?;
                if let Cause::Error {
                    message_and_irritants: Value::Pair(spot),
                } = raised.cause
                {
                    return Ok(self.pair(spot)?.first);
                }
                self.make_text(raised.message.len(), |_| Ok(raised.message))
            }
            Failing::Irritants => {
                let raised = self.raised_in(value)?;
                if let Cause::Error {
                    message_and_irritants: Value::Pair(spot),
                } = raised.cause
                {
                    return Ok(self.pair(spot)?.rest);
                }
                Ok(Value::Empty)
            }
            Failing::Kind => {
                let kind = self.raised_in(value)?.kind;
                self.symbol(kind.name()).map(Value::Symbol)
            }
            Failing::IsRefused => Ok(Value::Boolean(matches!(value, Value::Refusal(_)))),
            Failing::Reason => {
                if let Value::Refusal(reason) = value {
                    Ok(Value::Symbol(reason))
                } else {
                    Err(self.wrong_type(0, ("a refusal", value)))
                }
            }
        }
    }

    fn raised_in(&self, value: Value) -> Result<Raised, Fault> {
        if let Value::Failure(spot) = value {
            self.raised(spot).cloned()
        } else {
            Err(self.wrong_type(0, ("an error", value)))
        }
    }
}
