use crate::evaluation::{Called, Doing, Evaluation, Pending};
use crate::failure::Fault;
use crate::natives::Walking;
use crate::natives::arguments::value_at;
use crate::value::Value;

#[derive(Debug)]
pub struct Walk {
    walking: Walking,
    function: Value,
    whole: Vec<Value>,
    left: Vec<Value>,
    made: Vec<Value>,
    result: Value,
    pub(super) call: Option<Called>,
    at: usize,
}

impl Walk {
    fn takes_the_result(&self) -> bool {
        matches!(self.walking, Walking::Fold | Walking::FoldRight)
    }
}

impl Evaluation {
    pub(super) fn begin_to_walk(
        &mut self,
        walking: Walking,
        arguments: &[Value],
    ) -> Result<Doing, Fault> {
        let function = value_at(arguments, 0)?;
        if !function.is_a_function() {
            return Err(self.memory.wrong_type(0, ("a function", function)));
        }
        let (result, lists) = match walking {
            Walking::Fold => (value_at(arguments, 1)?, vec![value_at(arguments, 2)?]),
            Walking::FoldRight => {
                let mut items = self.memory.list_at(arguments, 2)?;
                items.reverse();
                (value_at(arguments, 1)?, vec![self.memory.list(&items)?])
            }
            Walking::Every => (Value::Boolean(true), vec![value_at(arguments, 1)?]),
            Walking::Map | Walking::ForEach | Walking::Filter | Walking::Find | Walking::Any => {
                let lists = arguments.get(1..).unwrap_or_default().to_vec();
                (Value::Boolean(false), lists)
            }
        };
        self.wait_for_a_call()?;
        self.enter_a_call()?;
        self.memory.budget.take(size_of::<Walk>())?;
        self.walk_on(Box::new(Walk {
            walking,
            function,
            whole: lists.clone(),
            left: lists,
            made: Vec::new(),
            result,
            call: self.call,
            at: self.at,
        }))
    }

    fn walk_on(&mut self, walk: Box<Walk>) -> Result<Doing, Fault> {
        let mut elements = Vec::new();
        for (index, list) in walk.left.iter().enumerate() {
            self.memory.budget.step(1)?;
            if let Value::Pair(spot) = *list {
                elements.push(self.memory.pair(spot)?.first);
            } else if *list == Value::Empty {
                return self.end_the_walk(&walk);
            } else {
                let place = index + if walk.takes_the_result() { 2 } else { 1 };
                let whole = value_at(&walk.whole, index)?;
                return Err(self.memory.wrong_type(place, ("a list", whole)));
            }
        }
        if walk.takes_the_result() {
            elements.push(walk.result);
        }
        let function = walk.function;
        self.is_called_directly = false;
        self.pending.push(Pending::Walk(walk));
        self.apply(function, elements)
    }

    fn end_the_walk(&mut self, walk: &Walk) -> Result<Doing, Fault> {
        let value = match walk.walking {
            Walking::Map | Walking::Filter => self.memory.list(&walk.made)?,
            Walking::ForEach | Walking::Find | Walking::Any => Value::Boolean(false),
            Walking::Every | Walking::Fold | Walking::FoldRight => walk.result,
        };
        Ok(self.leave_the_call(value))
    }

    pub(super) fn leave_the_call(&mut self, value: Value) -> Doing {
        self.memory.budget.leave();
        Doing::Give(value)
    }

    pub(super) fn go_on_walking(
        &mut self,
        mut walk: Box<Walk>,
        value: Value,
    ) -> Result<Doing, Fault> {
        self.at = walk.at;
        self.call = walk.call;
        let mut element = Value::Empty;
        for list in &mut walk.left {
            if let Value::Pair(spot) = *list {
                let pair = self.memory.pair(spot)?;
                element = pair.first;
                *list = pair.rest;
            }
        }
        match walk.walking {
            Walking::Map => walk.made.push(value),
            Walking::ForEach => {}
            Walking::Filter => {
                if value.is_true() {
                    walk.made.push(element);
                }
            }
            Walking::Find => {
                if value.is_true() {
                    return Ok(self.leave_the_call(element));
                }
            }
            Walking::Any => {
                if value.is_true() {
                    return Ok(self.leave_the_call(value));
                }
            }
            Walking::Every => {
                if !value.is_true() {
                    return Ok(self.leave_the_call(value));
                }
                walk.result = value;
            }
            Walking::Fold | Walking::FoldRight => walk.result = value,
        }
        self.walk_on(walk)
    }
}
