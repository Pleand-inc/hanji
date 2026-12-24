use hanji_lisp_rules::{Purpose, after, fits};

use crate::failure::{Fault, Kind, grouped};

const MEBIBYTE: usize = 1_048_576;
const BYTES_OF_TEXT_IN_A_STEP: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Limits {
    pub steps: usize,
    pub bytes: usize,
    pub depth: usize,
}

impl Limits {
    #[must_use]
    pub fn of(purpose: Purpose) -> Self {
        match purpose {
            Purpose::Loading | Purpose::Running => Self {
                steps: 1_000_000,
                bytes: 16 * MEBIBYTE,
                depth: 10_000,
            },
            Purpose::Building => Self {
                steps: 100_000,
                bytes: 4 * MEBIBYTE,
                depth: 10_000,
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Spent {
    pub steps: usize,
    pub bytes: usize,
    pub deepest: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Budget {
    limits: Limits,
    spent: Spent,
    depth: usize,
}

impl Budget {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            spent: Spent::default(),
            depth: 0,
        }
    }

    pub fn spent(&self) -> Spent {
        self.spent
    }

    pub fn bytes_left(&self) -> usize {
        self.limits.bytes - self.spent.bytes
    }

    pub fn step(&mut self, steps: usize) -> Result<(), Fault> {
        if !fits(self.spent.steps, steps, self.limits.steps) {
            return Err(past(
                Kind::LimitSteps,
                &format!("{} steps", grouped(self.limits.steps)),
            ));
        }
        self.spent.steps = after(self.spent.steps, steps);
        Ok(())
    }

    pub fn step_for_text(&mut self, bytes: usize) -> Result<(), Fault> {
        self.step(bytes.div_ceil(BYTES_OF_TEXT_IN_A_STEP))
    }

    pub fn take(&mut self, bytes: usize) -> Result<(), Fault> {
        if !fits(self.spent.bytes, bytes, self.limits.bytes) {
            return Err(self.lacks_memory());
        }
        self.spent.bytes = after(self.spent.bytes, bytes);
        Ok(())
    }

    pub fn lacks_memory(&self) -> Fault {
        past(
            Kind::LimitMemory,
            &format!("{} bytes of values", grouped(self.limits.bytes)),
        )
    }

    pub fn enter(&mut self) -> Result<(), Fault> {
        if !fits(self.depth, 1, self.limits.depth) {
            return Err(past(
                Kind::LimitDepth,
                &format!("{} calls inside each other", grouped(self.limits.depth)),
            ));
        }
        self.depth = after(self.depth, 1);
        self.spent.deepest = self.spent.deepest.max(self.depth);
        Ok(())
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    pub fn return_to(&mut self, depth: usize) {
        self.depth = depth.min(self.depth);
    }
}

fn past(kind: Kind, limit: &str) -> Fault {
    Fault::new(kind, format!("the evaluation passed its limit of {limit}"))
        .expecting(format!("at most {limit}"))
        .finding("more")
}
