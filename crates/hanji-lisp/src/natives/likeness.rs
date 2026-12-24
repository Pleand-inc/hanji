use crate::failure::Fault;
use crate::memory::Memory;
use crate::natives::Likeness;
use crate::natives::arguments::value_at;
use crate::value::{Spot, Value};

impl Memory {
    pub fn call_likeness(
        &mut self,
        likeness: Likeness,
        arguments: &[Value],
    ) -> Result<Value, Fault> {
        let value = value_at(arguments, 0)?;
        Ok(Value::Boolean(match likeness {
            Likeness::Not => !value.is_true(),
            Likeness::IsBoolean => matches!(value, Value::Boolean(_)),
            Likeness::IsProcedure => value.is_a_function(),
            Likeness::IsSame | Likeness::IsEquivalent => {
                value.is_equivalent_to(value_at(arguments, 1)?)
            }
            Likeness::IsEqual => self.are_equal(value, value_at(arguments, 1)?)?,
        }))
    }

    pub fn are_equal(&mut self, one: Value, another: Value) -> Result<bool, Fault> {
        let mut left = vec![(one, another)];
        while let Some(pair) = left.pop() {
            self.budget.step(1)?;
            let are_alike = match pair {
                (Value::Pair(one), Value::Pair(another)) => {
                    let one = self.pair(one)?;
                    let another = self.pair(another)?;
                    left.push((one.rest, another.rest));
                    left.push((one.first, another.first));
                    true
                }
                (Value::Text(one), Value::Text(another)) => self.are_equal_texts(one, another)?,
                (Value::Table(one), Value::Table(another)) => {
                    let entries = self.entries_side_by_side(one, another)?;
                    let have_the_same_names = entries.is_some();
                    left.extend(entries.unwrap_or_default());
                    have_the_same_names
                }
                (one, another) => one.is_equivalent_to(another),
            };
            if !are_alike {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn are_equal_texts(&mut self, one: Spot, another: Spot) -> Result<bool, Fault> {
        let bytes = self.text(one)?.len().min(self.text(another)?.len());
        self.budget.step_for_text(bytes)?;
        Ok(self.text(one)? == self.text(another)?)
    }

    fn entries_side_by_side(
        &mut self,
        one: Spot,
        another: Spot,
    ) -> Result<Option<Vec<(Value, Value)>>, Fault> {
        let count = self.table(one)?.len();
        if count != self.table(another)?.len() {
            return Ok(None);
        }
        let mut entries = Vec::new();
        for index in 0..count {
            let Some((name, value)) = self.table(one)?.get(index).copied() else {
                return Err(Fault::internal("an entry of a table"));
            };
            let Some(other) = self.value_under(another, name)? else {
                return Ok(None);
            };
            entries.push((value, other));
        }
        Ok(Some(entries))
    }
}
