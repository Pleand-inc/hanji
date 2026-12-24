use std::mem;

use crate::evaluation::{Called, Doing, Evaluation, Pending};
use crate::failure::Fault;
use crate::natives::arguments::value_at;
use crate::value::Value;

#[derive(Debug)]
pub struct Sorting {
    is_before: Value,
    items: Vec<Value>,
    merged: Vec<Value>,
    width: usize,
    left: usize,
    left_end: usize,
    right: usize,
    right_end: usize,
    pub(super) call: Option<Called>,
    at: usize,
}

impl Sorting {
    fn begin_a_merge(&mut self, from: usize) {
        let count = self.items.len();
        self.left = from.min(count);
        self.left_end = (from + self.width).min(count);
        self.right = self.left_end;
        self.right_end = (from + 2 * self.width).min(count);
    }

    fn keep(&mut self, from: usize, to: usize) {
        let kept = self.items.get(from..to).unwrap_or_default();
        self.merged.extend_from_slice(kept);
    }

    fn next_to_compare(&mut self) -> Option<Vec<Value>> {
        while self.width < self.items.len() {
            if self.left < self.left_end && self.right < self.right_end {
                let left = self.items.get(self.left).copied()?;
                let right = self.items.get(self.right).copied()?;
                return Some(vec![right, left]);
            }
            self.keep(self.left, self.left_end);
            self.keep(self.right, self.right_end);
            if self.right_end < self.items.len() {
                self.begin_a_merge(self.right_end);
            } else {
                self.items = mem::take(&mut self.merged);
                self.width *= 2;
                self.begin_a_merge(0);
            }
        }
        None
    }

    fn take_the_first(&mut self, is_the_right_one: bool) {
        if is_the_right_one {
            self.keep(self.right, self.right + 1);
            self.right += 1;
        } else {
            self.keep(self.left, self.left + 1);
            self.left += 1;
        }
    }
}

impl Evaluation {
    pub(super) fn begin_to_sort(&mut self, arguments: &[Value]) -> Result<Doing, Fault> {
        let items = self.memory.list_at(arguments, 0)?;
        let is_before = value_at(arguments, 1)?;
        if !is_before.is_a_function() {
            return Err(self.memory.wrong_type(1, ("a function", is_before)));
        }
        self.wait_for_a_call()?;
        self.enter_a_call()?;
        let bytes = size_of::<Sorting>() + 2 * size_of_val(items.as_slice());
        self.memory.budget.take(bytes)?;
        let mut sorting = Box::new(Sorting {
            is_before,
            items,
            merged: Vec::new(),
            width: 1,
            left: 0,
            left_end: 0,
            right: 0,
            right_end: 0,
            call: self.call,
            at: self.at,
        });
        sorting.begin_a_merge(0);
        self.sort_on(sorting)
    }

    fn sort_on(&mut self, mut sorting: Box<Sorting>) -> Result<Doing, Fault> {
        let Some(pair) = sorting.next_to_compare() else {
            let sorted = self.memory.list(&sorting.items)?;
            return Ok(self.leave_the_call(sorted));
        };
        let is_before = sorting.is_before;
        self.is_called_directly = false;
        self.pending.push(Pending::Sort(sorting));
        self.apply(is_before, pair)
    }

    pub(super) fn go_on_sorting(
        &mut self,
        mut sorting: Box<Sorting>,
        value: Value,
    ) -> Result<Doing, Fault> {
        self.at = sorting.at;
        self.call = sorting.call;
        sorting.take_the_first(value.is_true());
        self.sort_on(sorting)
    }
}
