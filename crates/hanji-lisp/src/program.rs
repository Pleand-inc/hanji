use crate::failure::Fault;
use crate::names::Symbol;
use crate::place::{Place, Span};
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Run {
    pub first: usize,
    pub count: usize,
}

impl Run {
    pub fn after_the_first(self) -> Self {
        Self {
            first: self.first + 1,
            count: self.count.saturating_sub(1),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Node {
    Constant(Value),
    Local {
        up: usize,
        index: usize,
        binding: usize,
    },
    Global(usize),
    Lambda(usize),
    If {
        test: usize,
        then: usize,
        otherwise: usize,
    },
    Sequence(Run),
    And(Run),
    Or(Run),
    Call(Run),
    Let(Run),
    Scope {
        slots: usize,
        items: Run,
    },
    Set {
        index: usize,
        value: usize,
    },
    Define {
        global: usize,
        value: usize,
    },
    Guard {
        body: usize,
        handler: usize,
    },
    RaiseAgain,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lambda {
    pub needed: usize,
    pub has_a_rest: bool,
    pub body: usize,
    pub name: Option<Symbol>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Definition {
    pub name: Symbol,
    pub span: Span,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct QuotedArgument {
    pub function: String,
    pub symbol: String,
    pub span: Span,
}

#[derive(Clone, Default, Debug)]
pub struct Program {
    pub files: Vec<String>,
    pub nodes: Vec<Node>,
    pub spans: Vec<Span>,
    pub lambdas: Vec<Lambda>,
    pub definitions: Vec<Definition>,
    pub bindings: Vec<Definition>,
    pub root: usize,
}

impl Program {
    pub fn node(&self, index: usize) -> Result<Node, Fault> {
        self.nodes
            .get(index)
            .copied()
            .ok_or_else(|| Fault::internal("a form"))
    }

    pub fn span(&self, index: usize) -> Span {
        self.spans.get(index).copied().unwrap_or_default()
    }

    pub fn lambda(&self, index: usize) -> Result<Lambda, Fault> {
        self.lambdas
            .get(index)
            .copied()
            .ok_or_else(|| Fault::internal("a function"))
    }

    pub fn place(&self, span: Span) -> Place {
        span.in_one_of(&self.files)
    }

    pub fn reserve(&mut self, span: Span) -> usize {
        self.nodes.push(Node::Constant(Value::Boolean(false)));
        self.spans.push(span);
        self.nodes.len() - 1
    }

    pub fn set(&mut self, index: usize, node: Node) {
        if let Some(place) = self.nodes.get_mut(index) {
            *place = node;
        }
    }
}
