mod asking;
mod calling;
mod placing;
mod raising;
mod sorting;
mod taking;
mod walking;

use std::mem;

use hanji_lisp_rules::Purpose;

use crate::budget::{Budget, Limits, Spent};
use crate::configuration::Configuration;
use crate::data::Data;
use crate::evaluation::sorting::Sorting;
use crate::evaluation::walking::Walk;
use crate::failure::{Failure, Fault, Kind};
use crate::language::Language;
use crate::memory::Memory;
use crate::names::Names;
use crate::place::Span;
use crate::program::{Node, Program, Run};
use crate::store::{Closure, World};
use crate::value::{Function, Object, Spot, Value};

const MOST_BYTES_OF_A_RESULT: usize = 65_536;
const MOST_BYTES_OF_A_WRITTEN_RESULT: usize = 4_096;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Written {
    pub span: Span,
    pub items: Vec<Self>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Argument {
    pub data: Data,
    pub span: Span,
    pub items: Vec<Written>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Call {
    pub name: String,
    pub properties: Vec<(String, Argument)>,
    pub arguments: Vec<Argument>,
    pub span: Span,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Objection {
    pub kind: Kind,
    pub message: String,
    pub expected: String,
    pub found: String,
    pub span: Option<Span>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Reply {
    Value(Data),
    Object { object: Object, bytes: usize },
    Refusal(String),
    Fails(Objection),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Turn {
    Paused,
    Asked(Call),
    Ended(Result<Data, Failure>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Called {
    lambda: usize,
    node: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Guarded {
    handler: usize,
    frame: Option<Spot>,
    call: Option<Called>,
    values: usize,
    depth: usize,
}

#[derive(Debug)]
enum Pending {
    Return {
        frame: Option<Spot>,
        call: Option<Called>,
    },
    Restore {
        frame: Option<Spot>,
    },
    Rest(Run),
    Choose {
        then: usize,
        otherwise: usize,
    },
    And(Run),
    Or(Run),
    Arguments {
        node: usize,
        left: Run,
        base: usize,
    },
    Bind {
        left: Run,
        base: usize,
    },
    Set {
        index: usize,
    },
    Define {
        global: usize,
    },
    Guard(Box<Guarded>),
    Walk(Box<Walk>),
    Sort(Box<Sorting>),
}

#[derive(Debug)]
enum Doing {
    Begin {
        function: Function,
        arguments: Vec<Data>,
    },
    Evaluate(usize),
    Give(Value),
    Ask(Call),
    RaiseAgain(Spot),
    AwaitAReply,
    TakeAReply(Reply),
    End(Result<Data, Failure>),
}

#[derive(Debug)]
pub struct Evaluation {
    purpose: Purpose,
    pub(crate) memory: Memory,
    program: Program,
    doing: Doing,
    pending: Vec<Pending>,
    values: Vec<Value>,
    frame: Option<Spot>,
    call: Option<Called>,
    at: usize,
    is_called_directly: bool,
    writes_its_value: bool,
    pub(crate) has_ended_well: bool,
}

impl Evaluation {
    #[must_use]
    pub fn of(function: Function, purpose: Purpose, arguments: Vec<Data>) -> Self {
        let memory = Memory {
            kept: World::default(),
            own: World::default(),
            budget: Budget::new(Limits::of(purpose)),
            language: Language::default(),
        };
        Self {
            purpose,
            ..Self::doing(
                memory,
                Doing::Begin {
                    function,
                    arguments,
                },
            )
        }
    }

    pub(crate) fn of_all_files(memory: Memory, root: usize) -> Self {
        Self::doing(memory, Doing::Evaluate(root))
    }

    fn doing(memory: Memory, doing: Doing) -> Self {
        Self {
            purpose: Purpose::Loading,
            memory,
            program: Program::default(),
            doing,
            pending: Vec::new(),
            values: Vec::new(),
            frame: None,
            call: None,
            at: 0,
            is_called_directly: false,
            writes_its_value: false,
            has_ended_well: false,
        }
    }

    #[must_use]
    pub fn writing_its_value(self) -> Self {
        Self {
            writes_its_value: true,
            ..self
        }
    }

    #[must_use]
    pub fn within(mut self, limits: Limits) -> Self {
        self.memory.budget = Budget::new(limits);
        self
    }

    #[must_use]
    pub fn spent(&self) -> Spent {
        self.memory.budget.spent()
    }

    pub fn reply(&mut self, reply: Reply) {
        if matches!(self.doing, Doing::AwaitAReply) {
            self.doing = Doing::TakeAReply(reply);
        }
    }

    pub fn advance(&mut self, configuration: &mut Configuration, steps: usize) -> Turn {
        self.trade_with(configuration);
        let turn = self.go_on(steps);
        self.trade_with(configuration);
        turn
    }

    fn trade_with(&mut self, configuration: &mut Configuration) {
        mem::swap(&mut self.program, &mut configuration.program);
        mem::swap(&mut self.memory.kept, &mut configuration.world);
        mem::swap(&mut self.memory.language, &mut configuration.language);
    }

    fn go_on(&mut self, steps: usize) -> Turn {
        let last = self.spent().steps.saturating_add(steps);
        while self.spent().steps < last {
            let doing = mem::replace(&mut self.doing, Doing::AwaitAReply);
            let next = match doing {
                Doing::Begin {
                    function,
                    arguments,
                } => self.begin(function, arguments),
                Doing::Evaluate(node) => self.evaluate(node),
                Doing::Give(value) => self.give(value),
                Doing::Ask(call) => return Turn::Asked(call),
                Doing::RaiseAgain(spot) => self.raise_again(spot),
                Doing::AwaitAReply => return Turn::Paused,
                Doing::TakeAReply(reply) => self.take(reply),
                Doing::End(result) => {
                    self.has_ended_well = result.is_ok();
                    return Turn::Ended(result);
                }
            };
            self.doing = next.unwrap_or_else(|fault| self.fail(fault));
        }
        Turn::Paused
    }

    fn begin(&mut self, function: Function, arguments: Vec<Data>) -> Result<Doing, Fault> {
        self.memory.own.names = Names::after(&self.memory.kept.names);
        if !function.outlives_its_evaluation() {
            return Err(Fault::internal("a function of another evaluation"));
        }
        if let Value::Closure(spot) = function.0 {
            let Closure { lambda, .. } = self.memory.closure(spot)?;
            self.at = self.program.lambda(lambda)?.body;
        }
        let values = arguments
            .into_iter()
            .map(|data| self.memory.copied_in(data))
            .collect::<Result<Vec<_>, _>>()?;
        let doing = self.apply(function.0, values)?;
        self.call = None;
        Ok(doing)
    }

    fn evaluate(&mut self, node: usize) -> Result<Doing, Fault> {
        self.at = node;
        self.memory.budget.step(1)?;
        match self.program.node(node)? {
            Node::Constant(value) => Ok(Doing::Give(value)),
            Node::Local { up, index, binding } => self.read_a_variable((up, index), binding),
            Node::Global(index) => self.read_a_definition(index),
            Node::Lambda(lambda) => {
                let frame = self.frame;
                let closure = self.memory.make_closure(Closure { lambda, frame })?;
                Ok(Doing::Give(closure))
            }
            Node::If {
                test,
                then,
                otherwise,
            } => {
                self.pending.push(Pending::Choose { then, otherwise });
                Ok(Doing::Evaluate(test))
            }
            Node::Sequence(run) => Ok(self.run_in_order(run)),
            Node::And(run) => Ok(self.run_while(run, Pending::And)),
            Node::Or(run) => Ok(self.run_while(run, Pending::Or)),
            Node::Call(run) => {
                self.pending.push(Pending::Arguments {
                    node,
                    left: run.after_the_first(),
                    base: self.values.len(),
                });
                Ok(Doing::Evaluate(run.first))
            }
            Node::Let(run) => self.bind(run, self.values.len()),
            Node::Scope { slots, items } => {
                let frame = self.memory.frame_without_values(self.frame, slots)?;
                self.move_into(frame);
                Ok(self.run_in_order(items))
            }
            Node::Set { index, value } => {
                self.pending.push(Pending::Set { index });
                Ok(Doing::Evaluate(value))
            }
            Node::Define { global, value } => {
                self.pending.push(Pending::Define { global });
                Ok(Doing::Evaluate(value))
            }
            Node::Guard { body, handler } => {
                self.pending.push(Pending::Guard(Box::new(Guarded {
                    handler,
                    frame: self.frame,
                    call: self.call,
                    values: self.values.len(),
                    depth: self.memory.budget.depth(),
                })));
                Ok(Doing::Evaluate(body))
            }
            Node::RaiseAgain => self.raise_what_was_caught(),
        }
    }

    fn read_a_variable(
        &mut self,
        (up, index): (usize, usize),
        binding: usize,
    ) -> Result<Doing, Fault> {
        let frame = self.memory.frame_above(self.frame, up)?;
        if let Some(value) = self.memory.slot(frame, index)? {
            return Ok(Doing::Give(value));
        }
        let definition = self
            .program
            .bindings
            .get(binding)
            .copied()
            .ok_or_else(|| Fault::internal("a variable"))?;
        Err(self.read_too_early(definition))
    }

    fn read_a_definition(&mut self, index: usize) -> Result<Doing, Fault> {
        if let Some(value) = self.memory.global(index)? {
            return Ok(Doing::Give(value));
        }
        let definition = self
            .program
            .definitions
            .get(index)
            .copied()
            .ok_or_else(|| Fault::internal("a definition"))?;
        Err(self.read_too_early(definition))
    }

    fn run_in_order(&mut self, run: Run) -> Doing {
        if run.count > 1 {
            self.pending.push(Pending::Rest(run.after_the_first()));
        }
        Doing::Evaluate(run.first)
    }

    fn run_while(&mut self, run: Run, connection: fn(Run) -> Pending) -> Doing {
        if run.count > 1 {
            self.pending.push(connection(run.after_the_first()));
        }
        Doing::Evaluate(run.first)
    }

    fn bind(&mut self, left: Run, base: usize) -> Result<Doing, Fault> {
        if left.count > 0 {
            self.pending.push(Pending::Bind {
                left: left.after_the_first(),
                base,
            });
            return Ok(Doing::Evaluate(left.first));
        }
        let values = self.values.split_off(base);
        let frame = self.memory.frame_with(self.frame, &values)?;
        self.move_into(frame);
        Ok(Doing::Evaluate(left.first))
    }

    fn move_into(&mut self, frame: Spot) {
        let is_restored_by_a_return = matches!(
            self.pending.last(),
            None | Some(
                Pending::Return { .. }
                    | Pending::Restore { .. }
                    | Pending::Walk(_)
                    | Pending::Sort(_)
            )
        );
        if !is_restored_by_a_return {
            self.pending.push(Pending::Restore { frame: self.frame });
        }
        self.frame = Some(frame);
    }

    fn give(&mut self, value: Value) -> Result<Doing, Fault> {
        let Some(pending) = self.pending.pop() else {
            return self.end_with(value);
        };
        match pending {
            Pending::Return { frame, call } => {
                self.frame = frame;
                self.call = call;
                self.memory.budget.leave();
                Ok(Doing::Give(value))
            }
            Pending::Restore { frame } => {
                self.frame = frame;
                Ok(Doing::Give(value))
            }
            Pending::Rest(run) => Ok(self.run_in_order(run)),
            Pending::Choose { then, otherwise } => Ok(Doing::Evaluate(if value.is_true() {
                then
            } else {
                otherwise
            })),
            Pending::And(run) if value.is_true() => Ok(self.run_while(run, Pending::And)),
            Pending::Or(run) if !value.is_true() => Ok(self.run_while(run, Pending::Or)),
            Pending::And(_) | Pending::Or(_) | Pending::Guard(_) => Ok(Doing::Give(value)),
            Pending::Arguments { node, left, base } => {
                self.values.push(value);
                self.take_an_argument((node, base), left)
            }
            Pending::Bind { left, base } => {
                self.values.push(value);
                self.bind(left, base)
            }
            Pending::Set { index } => {
                let frame = self.frame.ok_or_else(|| Fault::internal("a scope"))?;
                self.memory.fill_slot((frame, index), value)?;
                Ok(Doing::Give(Value::Boolean(false)))
            }
            Pending::Define { global } => {
                self.memory.define(global, value)?;
                Ok(Doing::Give(Value::Boolean(false)))
            }
            Pending::Walk(walk) => self.go_on_walking(walk, value),
            Pending::Sort(sorting) => self.go_on_sorting(sorting, value),
        }
    }

    fn take_an_argument(
        &mut self,
        (node, base): (usize, usize),
        left: Run,
    ) -> Result<Doing, Fault> {
        if left.count > 0 {
            self.pending.push(Pending::Arguments {
                node,
                left: left.after_the_first(),
                base,
            });
            return Ok(Doing::Evaluate(left.first));
        }
        let mut arguments = self.values.split_off(base);
        if arguments.is_empty() {
            return Err(Fault::internal("a function that is called"));
        }
        let function = arguments.remove(0);
        self.at = node;
        self.is_called_directly = true;
        self.apply(function, arguments)
    }

    fn end_with(&mut self, value: Value) -> Result<Doing, Fault> {
        if self.writes_its_value && !matches!(value, Value::Refusal(_)) {
            let written = self
                .memory
                .written_up_to(value, MOST_BYTES_OF_A_WRITTEN_RESULT)?;
            return Ok(Doing::End(Ok(Data::Text(written))));
        }
        let mut budget = Budget::new(Limits::of(self.purpose));
        let copied = self
            .memory
            .copied_out(value, (MOST_BYTES_OF_A_RESULT, &mut budget));
        let result = match copied {
            Ok(copied) => copied.data,
            Err(_) => Data::Other(self.memory.described(value)?),
        };
        Ok(Doing::End(Ok(result)))
    }
}
