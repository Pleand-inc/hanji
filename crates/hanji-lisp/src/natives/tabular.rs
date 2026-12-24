use crate::failure::{Fault, Kind};
use crate::memory::Memory;
use crate::names::{Symbol, as_told};
use crate::natives::Tabular;
use crate::natives::arguments::{out_of_range, value_at};
use crate::value::{Spot, Value};

const BYTES_IN_A_LIST_OF_NAMES: usize = 400;

impl Memory {
    pub fn call_tabular(&mut self, tabular: Tabular, arguments: &[Value]) -> Result<Value, Fault> {
        match tabular {
            Tabular::Table => self.new_table(arguments),
            Tabular::IsTable => Ok(Value::Boolean(matches!(
                value_at(arguments, 0)?,
                Value::Table(_)
            ))),
            Tabular::Get => self.get(arguments),
            Tabular::Put => self.put(arguments),
            Tabular::Has => {
                let table = self.table_at(arguments, 0)?;
                let name = self.property_at(arguments, 1)?;
                Ok(Value::Boolean(self.value_under(table, name)?.is_some()))
            }
            Tabular::Keys => {
                let table = self.table_at(arguments, 0)?;
                let names: Vec<_> = self
                    .table(table)?
                    .iter()
                    .map(|(name, _)| Value::Symbol(*name))
                    .collect();
                self.budget.step(names.len())?;
                self.list(&names)
            }
        }
    }

    pub fn value_under(&mut self, table: Spot, name: Symbol) -> Result<Option<Value>, Fault> {
        let entries = self.table(table)?;
        let found = entries.iter().position(|(held, _)| *held == name);
        let value = found
            .and_then(|place| entries.get(place))
            .map(|(_, value)| *value);
        let looked_at = found.map_or(entries.len(), |place| place + 1);
        self.budget.step(looked_at)?;
        Ok(value)
    }

    fn new_table(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let mut entries = Vec::new();
        for place in (0..arguments.len()).step_by(2) {
            let name = self.property_at(arguments, place)?;
            let Some(value) = arguments.get(place + 1) else {
                return Err(Fault::new(Kind::Arguments, "a name has no value")
                    .expecting("a value after each name")
                    .finding(format!("nothing after {}", as_told(self.word(name)?))));
            };
            self.budget.step(entries.len() + 1)?;
            if entries.iter().any(|(held, _)| *held == name) {
                return Err(Fault::new(Kind::Value, "a name stands twice in one table")
                    .expecting("each name once")
                    .finding(format!("{} twice", as_told(self.word(name)?))));
            }
            entries.push((name, *value));
        }
        self.make_table(entries.len(), |_| Ok(entries))
    }

    fn get(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let table = self.table_at(arguments, 0)?;
        let name = self.property_at(arguments, 1)?;
        if let Some(value) = self.value_under(table, name)? {
            return Ok(value);
        }
        if let Some(value) = arguments.get(2) {
            return Ok(*value);
        }
        let name = as_told(self.word(name)?);
        Err(out_of_range(1, &self.names_of(table)?, &name)
            .saying(format!("the table has no {name}")))
    }

    fn names_of(&self, table: Spot) -> Result<String, Fault> {
        let mut names = String::new();
        for (name, _) in self.table(table)? {
            if names.len() > BYTES_IN_A_LIST_OF_NAMES {
                names.push_str(", …");
                break;
            }
            let separator = if names.is_empty() { "one of " } else { ", " };
            names.push_str(separator);
            names.push_str(&as_told(self.word(*name)?));
        }
        if names.is_empty() {
            names.push_str("a table that has names");
        }
        Ok(names)
    }

    fn put(&mut self, arguments: &[Value]) -> Result<Value, Fault> {
        let table = self.table_at(arguments, 0)?;
        let name = self.property_at(arguments, 1)?;
        let value = value_at(arguments, 2)?;
        let is_new = self.value_under(table, name)?.is_none();
        let count = self.table(table)?.len() + usize::from(is_new);
        self.budget.step(count)?;
        self.make_table(count, |memory| {
            let mut entries = memory.table(table)?.to_vec();
            if let Some(entry) = entries.iter_mut().find(|(held, _)| *held == name) {
                entry.1 = value;
            } else {
                entries.push((name, value));
            }
            Ok(entries)
        })
    }
}
