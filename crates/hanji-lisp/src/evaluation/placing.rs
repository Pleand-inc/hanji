use crate::data::Data;
use crate::evaluation::{Argument, Evaluation, Written};
use crate::failure::Fault;
use crate::natives::{Listing, Native, Tabular};
use crate::place::Span;
use crate::program::Node;
use crate::value::Value;

impl Evaluation {
    pub(super) fn argument(&self, place: usize, data: Data) -> Result<Argument, Fault> {
        Ok(match self.node_of_an_argument(place)? {
            Some(node) => Argument {
                data,
                span: self.program.span(node),
                items: self.items_written_at(node)?,
            },
            None => Argument {
                data,
                span: self.program.span(self.at),
                items: Vec::new(),
            },
        })
    }

    pub(super) fn span_of_an_argument(&self, place: usize) -> Option<Span> {
        self.node_of_an_argument(place)
            .ok()?
            .map(|node| self.program.span(node))
    }

    fn node_of_an_argument(&self, place: usize) -> Result<Option<usize>, Fault> {
        let Node::Call(run) = self.program.node(self.at)? else {
            return Ok(None);
        };
        let arguments = run.after_the_first();
        Ok((self.is_called_directly && place < arguments.count).then_some(arguments.first + place))
    }

    fn items_written_at(&self, node: usize) -> Result<Vec<Written>, Fault> {
        let Node::Call(run) = self.program.node(node)? else {
            return Ok(Vec::new());
        };
        let Node::Constant(Value::Native(index)) = self.program.node(run.first)? else {
            return Ok(Vec::new());
        };
        let native = self.memory.language.native(index)?.native;
        let given = run.after_the_first();
        let (first, step) = if native == Native::Tabular(Tabular::Table) {
            (1, 2)
        } else if native == Native::Listing(Listing::List) {
            (0, 1)
        } else {
            return Ok(Vec::new());
        };
        (first..given.count)
            .step_by(step)
            .map(|place| {
                let node = given.first + place;
                Ok(Written {
                    span: self.program.span(node),
                    items: self.items_written_at(node)?,
                })
            })
            .collect()
    }
}
