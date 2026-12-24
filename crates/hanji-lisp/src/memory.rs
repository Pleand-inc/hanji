use crate::budget::Budget;
use crate::failure::Fault;
use crate::language::Language;
use crate::names::Symbol;
use crate::store::{Closure, Entry, Frame, Pair, Raised, Store, World};
use crate::value::{Spot, Value};

#[derive(Debug)]
pub struct Memory {
    pub kept: World,
    pub own: World,
    pub budget: Budget,
    pub language: Language,
}

impl Memory {
    fn store_of(&self, spot: Spot) -> &Store {
        if spot.kept == self.own.is_kept {
            &self.own.store
        } else {
            &self.kept.store
        }
    }

    pub fn pair(&self, spot: Spot) -> Result<Pair, Fault> {
        self.store_of(spot)
            .pairs
            .get(spot.position())
            .copied()
            .ok_or_else(|| Fault::internal("a pair"))
    }

    pub fn text(&self, spot: Spot) -> Result<&str, Fault> {
        self.store_of(spot)
            .texts
            .get(spot.position())
            .map(AsRef::as_ref)
            .ok_or_else(|| Fault::internal("a string"))
    }

    pub fn table(&self, spot: Spot) -> Result<&[Entry], Fault> {
        self.store_of(spot)
            .tables
            .get(spot.position())
            .map(Vec::as_slice)
            .ok_or_else(|| Fault::internal("a table"))
    }

    pub fn closure(&self, spot: Spot) -> Result<Closure, Fault> {
        self.store_of(spot)
            .closures
            .get(spot.position())
            .copied()
            .ok_or_else(|| Fault::internal("a function"))
    }

    fn frame(&self, spot: Spot) -> Result<Frame, Fault> {
        self.store_of(spot)
            .frames
            .get(spot.position())
            .copied()
            .ok_or_else(|| Fault::internal("a scope"))
    }

    pub fn raised(&self, spot: Spot) -> Result<&Raised, Fault> {
        self.store_of(spot)
            .failures
            .get(spot.position())
            .ok_or_else(|| Fault::internal("an error"))
    }

    pub fn word(&self, symbol: Symbol) -> Result<&str, Fault> {
        let names = if self.own.names.holds(symbol) {
            &self.own.names
        } else {
            &self.kept.names
        };
        names.word(symbol).ok_or_else(|| Fault::internal("a name"))
    }

    pub fn symbol(&mut self, word: &str) -> Result<Symbol, Fault> {
        let known = self
            .kept
            .names
            .symbol_of(word)
            .or_else(|| self.own.names.symbol_of(word));
        if let Some(symbol) = known {
            return Ok(symbol);
        }
        self.budget.take(size_of::<String>() + word.len())?;
        self.own.names.add(word)
    }

    pub fn global(&self, index: usize) -> Result<Option<Value>, Fault> {
        let world = if self.own.is_kept {
            &self.own
        } else {
            &self.kept
        };
        world
            .globals
            .get(index)
            .copied()
            .ok_or_else(|| Fault::internal("a definition"))
    }

    pub fn define(&mut self, index: usize, value: Value) -> Result<(), Fault> {
        let place = self
            .own
            .globals
            .get_mut(index)
            .ok_or_else(|| Fault::internal("a definition"))?;
        *place = Some(value);
        Ok(())
    }

    pub fn cons(&mut self, first: Value, rest: Value) -> Result<Value, Fault> {
        self.budget.take(size_of::<Pair>())?;
        let spot = self.own.spot_of_the_next(&self.own.store.pairs)?;
        self.own.store.pairs.push(Pair { first, rest });
        Ok(Value::Pair(spot))
    }

    pub fn list(&mut self, items: &[Value]) -> Result<Value, Fault> {
        self.list_before(items, Value::Empty)
    }

    pub fn list_before(&mut self, items: &[Value], rest: Value) -> Result<Value, Fault> {
        items
            .iter()
            .rev()
            .try_fold(rest, |rest, item| self.cons(*item, rest))
    }

    pub fn make_text(
        &mut self,
        bytes: usize,
        make: impl FnOnce(&Self) -> Result<String, Fault>,
    ) -> Result<Value, Fault> {
        self.budget.step_for_text(bytes)?;
        self.budget.take(size_of::<Box<str>>() + bytes)?;
        let text = make(self)?;
        let spot = self.own.spot_of_the_next(&self.own.store.texts)?;
        self.own.store.texts.push(text.into_boxed_str());
        Ok(Value::Text(spot))
    }

    pub fn make_table(
        &mut self,
        count: usize,
        make: impl FnOnce(&Self) -> Result<Vec<Entry>, Fault>,
    ) -> Result<Value, Fault> {
        self.budget
            .take(size_of::<Vec<Entry>>() + count.saturating_mul(size_of::<Entry>()))?;
        let entries = make(self)?;
        let spot = self.own.spot_of_the_next(&self.own.store.tables)?;
        self.own.store.tables.push(entries);
        Ok(Value::Table(spot))
    }

    pub fn make_closure(&mut self, closure: Closure) -> Result<Value, Fault> {
        self.budget.take(size_of::<Closure>())?;
        let spot = self.own.spot_of_the_next(&self.own.store.closures)?;
        self.own.store.closures.push(closure);
        Ok(Value::Closure(spot))
    }

    pub fn make_failure(&mut self, raised: Raised) -> Result<Value, Fault> {
        let bytes = raised.message.len() + raised.expected.len() + raised.found.len();
        self.budget.take(size_of::<Raised>() + bytes)?;
        let spot = self.own.spot_of_the_next(&self.own.store.failures)?;
        self.own.store.failures.push(raised);
        Ok(Value::Failure(spot))
    }

    fn open_frame(&mut self, parent: Option<Spot>, count: usize) -> Result<Spot, Fault> {
        self.budget
            .take(size_of::<Frame>() + count.saturating_mul(size_of::<Option<Value>>()))?;
        let spot = self.own.spot_of_the_next(&self.own.store.frames)?;
        self.own.store.frames.push(Frame {
            parent,
            first: self.own.store.slots.len(),
            count,
        });
        Ok(spot)
    }

    pub fn frame_with(&mut self, parent: Option<Spot>, values: &[Value]) -> Result<Spot, Fault> {
        let spot = self.open_frame(parent, values.len())?;
        self.own
            .store
            .slots
            .extend(values.iter().copied().map(Some));
        Ok(spot)
    }

    pub fn frame_without_values(
        &mut self,
        parent: Option<Spot>,
        count: usize,
    ) -> Result<Spot, Fault> {
        let spot = self.open_frame(parent, count)?;
        let slots = self.own.store.slots.len();
        self.own.store.slots.resize(slots + count, None);
        Ok(spot)
    }

    pub fn frame_above(&self, frame: Option<Spot>, up: usize) -> Result<Spot, Fault> {
        let mut found = frame.ok_or_else(|| Fault::internal("a scope"))?;
        for _step in 0..up {
            found = self
                .frame(found)?
                .parent
                .ok_or_else(|| Fault::internal("a scope"))?;
        }
        Ok(found)
    }

    pub fn slot(&self, frame: Spot, index: usize) -> Result<Option<Value>, Fault> {
        let first = self.frame(frame)?.first;
        self.store_of(frame)
            .slots
            .get(first + index)
            .copied()
            .ok_or_else(|| Fault::internal("a variable"))
    }

    pub fn fill_slot(&mut self, place: (Spot, usize), value: Value) -> Result<(), Fault> {
        let (frame, index) = place;
        let first = self.frame(frame)?.first;
        let slot = self
            .own
            .store
            .slots
            .get_mut(first + index)
            .ok_or_else(|| Fault::internal("a variable"))?;
        *slot = Some(value);
        Ok(())
    }
}
