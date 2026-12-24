use std::mem;

use crate::budget::Spent;
use crate::evaluation::{Evaluation, Reply, Turn};
use crate::language::Language;
use crate::memory::Memory;
use crate::place::{Place, Span};
use crate::program::{Node, Program, QuotedArgument};
use crate::store::World;
use crate::value::{Function, Value};

#[derive(Default, Debug)]
pub struct Configuration {
    pub(crate) program: Program,
    pub(crate) world: World,
    pub(crate) language: Language,
}

#[derive(Debug)]
pub struct Loading {
    evaluation: Evaluation,
    configuration: Configuration,
}

impl Loading {
    pub(crate) fn of(program: Program, mut memory: Memory) -> Self {
        memory.own.globals.resize(program.definitions.len(), None);
        let language = mem::take(&mut memory.language);
        Self {
            evaluation: Evaluation::of_all_files(memory, program.root),
            configuration: Configuration {
                program,
                world: World::default(),
                language,
            },
        }
    }

    pub fn advance(&mut self, steps: usize) -> Turn {
        self.evaluation.advance(&mut self.configuration, steps)
    }

    pub fn reply(&mut self, reply: Reply) {
        self.evaluation.reply(reply);
    }

    #[must_use]
    pub fn spent(&self) -> Spent {
        self.evaluation.spent()
    }

    #[must_use]
    pub fn place_of(&self, span: Span) -> Place {
        self.configuration.place_of(span)
    }

    #[must_use]
    pub fn end(self) -> Option<Configuration> {
        self.evaluation.has_ended_well.then_some(Configuration {
            world: self.evaluation.memory.own,
            ..self.configuration
        })
    }
}

impl Configuration {
    #[must_use]
    pub fn files(&self) -> &[String] {
        &self.program.files
    }

    #[must_use]
    pub fn place_of(&self, span: Span) -> Place {
        self.program.place(span)
    }

    #[must_use]
    pub fn takes(&self, function: Function, count: usize) -> bool {
        let Some((least, most)) = self.counts_of(function) else {
            return false;
        };
        count >= least && most.is_none_or(|most| count <= most)
    }

    fn counts_of(&self, function: Function) -> Option<(usize, Option<usize>)> {
        if let Value::Closure(spot) = function.0 {
            let is_kept = spot.kept;
            let closure = self.world.store.closures.get(spot.position())?;
            let lambda = self.program.lambda(closure.lambda).ok()?;
            let most = (!lambda.has_a_rest).then_some(lambda.needed);
            is_kept.then_some((lambda.needed, most))
        } else if let Value::Native(index) = function.0 {
            let counted = self.language.native(index).ok()?;
            Some((counted.least, counted.most))
        } else if let Value::Offered(index) = function.0 {
            let shape = &self.language.offer(index).ok()?.shape;
            let most = shape
                .rest
                .is_none()
                .then_some(shape.needed.len() + shape.optional.len());
            Some((shape.needed.len(), most))
        } else {
            None
        }
    }

    #[must_use]
    pub fn quoted_arguments(&self) -> Vec<QuotedArgument> {
        self.program
            .nodes
            .iter()
            .filter_map(|node| self.quoted_argument_of(*node))
            .collect()
    }

    fn quoted_argument_of(&self, node: Node) -> Option<QuotedArgument> {
        let Node::Call(run) = node else {
            return None;
        };
        let argument = run.after_the_first();
        if argument.count == 0 {
            return None;
        }
        let function = self.program.node(run.first).ok()?;
        let quoted = self.program.node(argument.first).ok()?;
        let (Node::Constant(Value::Offered(index)), Node::Constant(Value::Symbol(symbol))) =
            (function, quoted)
        else {
            return None;
        };
        Some(QuotedArgument {
            function: self.language.offer(index).ok()?.name.clone(),
            symbol: self.world.names.word(symbol)?.to_owned(),
            span: self.program.span(argument.first),
        })
    }
}
