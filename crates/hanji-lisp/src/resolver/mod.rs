mod binding;
mod branching;
mod quoting;

use std::collections::{HashMap, HashSet};

use crate::failure::{Fault, Kind, Problem};
use crate::language::{Hint, Meaning};
use crate::memory::Memory;
use crate::names::{Symbol, is_a_property};
use crate::natives::{FormName, Native};
use crate::place::Span;
use crate::program::{Definition, Node, Program, Run};
use crate::reader::{Form, MOST_PROBLEMS, Written, children_of};
use crate::resolver::binding::{Defined, Scope, View};
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Task {
    form: usize,
    node: usize,
    view: Option<View>,
    name: Option<Symbol>,
    level: usize,
}

impl Task {
    fn new(form: usize, node: usize) -> Self {
        Self {
            form,
            node,
            view: None,
            name: None,
            level: 0,
        }
    }

    fn seen_from(self, view: Option<View>) -> Self {
        Self { view, ..self }
    }

    fn named(self, name: Option<Symbol>) -> Self {
        Self { name, ..self }
    }

    fn at_level(self, level: usize) -> Self {
        Self { level, ..self }
    }

    fn at_node(self, node: usize) -> Self {
        Self { node, ..self }
    }
}

enum Found {
    Local(Node),
    Global(usize),
    Language(Meaning),
    Nothing,
}

#[derive(Debug)]
pub struct Resolver {
    pub forms: Vec<Form>,
    pub lost_definitions: HashSet<Symbol>,
    pub memory: Memory,
    pub program: Program,
    pub problems: Vec<Problem>,
    scopes: Vec<Scope>,
    tasks: Vec<Task>,
    globals: HashMap<Symbol, usize>,
}

impl Resolver {
    pub fn new(memory: Memory, files: Vec<String>) -> Self {
        Self {
            forms: Vec::new(),
            lost_definitions: HashSet::new(),
            memory,
            program: Program {
                files,
                ..Program::default()
            },
            problems: Vec::new(),
            scopes: Vec::new(),
            tasks: Vec::new(),
            globals: HashMap::new(),
        }
    }

    pub fn resolve_all(&mut self, in_order_of_evaluation: &[usize]) {
        let mut in_order_of_files = in_order_of_evaluation.to_vec();
        in_order_of_files.sort_unstable();
        for form in &in_order_of_files {
            if let Err(problem) = self.declare(*form) {
                self.problems.push(problem);
            }
        }
        let items = self.reserve(in_order_of_evaluation);
        self.program.root = self.program.reserve(Span::default());
        if items.count > 0 {
            self.program.set(self.program.root, Node::Sequence(items));
        }
        let mut nodes: Vec<_> = in_order_of_evaluation
            .iter()
            .copied()
            .zip(items.first..)
            .collect();
        nodes.sort_unstable();
        for (form, node) in nodes {
            if self.problems.len() >= MOST_PROBLEMS {
                return;
            }
            if let Err(problem) = self.resolve_at_the_top(Task::new(form, node)) {
                self.problems.push(problem);
            }
            self.finish_the_tasks();
        }
    }

    fn finish_the_tasks(&mut self) {
        while let Some(task) = self.tasks.pop() {
            if self.problems.len() >= MOST_PROBLEMS {
                self.tasks.clear();
                return;
            }
            let before = self.tasks.len();
            if let Err(problem) = self.resolve(task) {
                self.problems.push(problem);
            }
            if let Some(added) = self.tasks.get_mut(before..) {
                added.sort_by_key(|added| std::cmp::Reverse(added.form));
            }
        }
    }

    fn declare(&mut self, form: usize) -> Result<(), Problem> {
        if self.form_at_the_head(form, None) != Some(FormName::Define) {
            return Ok(());
        }
        let Ok(definition) = self.definition(form) else {
            return Ok(());
        };
        let name = self.name_to_bind(definition.name)?;
        let span = self.span(definition.name);
        let word = self.word(name);
        if let Some(meaning) = self.memory.language.meaning_of(name) {
            let owner = match meaning {
                Meaning::Form(_) | Meaning::Native(_) => "the language",
                Meaning::Offered(_) => "the app",
            };
            return Err(
                Fault::new(Kind::Duplicate, format!("{owner} has the name `{word}`"))
                    .expecting("another name")
                    .finding(format!("`{word}`"))
                    .at(span),
            );
        }
        if let Some(known) = self.globals.get(&name) {
            let first = self
                .program
                .definitions
                .get(*known)
                .map_or_default(|definition| self.program.place(definition.span).to_string());
            return Err(twice(&word, &first).at(span));
        }
        self.globals.insert(name, self.program.definitions.len());
        self.program.definitions.push(Definition { name, span });
        Ok(())
    }

    fn resolve_at_the_top(&mut self, task: Task) -> Result<(), Problem> {
        if self.form_at_the_head(task.form, None) != Some(FormName::Define) {
            self.tasks.push(task);
            return Ok(());
        }
        let definition = self.definition(task.form)?;
        let Ok(name) = self.name_to_bind(definition.name) else {
            return Ok(());
        };
        let Some(global) = self.globals.get(&name).copied() else {
            return Ok(());
        };
        let value = self.program.reserve(self.span(task.form));
        self.program.set(task.node, Node::Define { global, value });
        self.resolve_what_is_defined(task.at_node(value).named(Some(name)), definition.value)
    }

    fn resolve_what_is_defined(&mut self, task: Task, value: Defined) -> Result<(), Problem> {
        match value {
            Defined::Form(form) => {
                self.tasks.push(Task { form, ..task });
                Ok(())
            }
            Defined::Function(function) => self.lambda(task, function),
        }
    }

    fn resolve(&mut self, task: Task) -> Result<(), Problem> {
        let span = self.span(task.form);
        if let Some(place) = self.program.spans.get_mut(task.node) {
            *place = span;
        }
        if task.level > 0 {
            return self.template(task);
        }
        match self.written(task.form) {
            Written::Boolean(_) | Written::Number(_) | Written::Text(_) => {
                self.constant(task, task.form)
            }
            Written::Symbol(symbol) => self.name(task, symbol),
            Written::Dotted => Err(Fault::new(Kind::Type, "a call is no pair with a dot")
                .expecting("a list without a dot")
                .finding("a dot")
                .at(span)),
            Written::List => {
                let items = children_of(&self.forms, task.form);
                let Some(head) = items.first() else {
                    return Err(Fault::new(Kind::Type, "the empty list calls nothing")
                        .expecting("a function in the first place, or `'()` for the empty list")
                        .finding("`()`")
                        .at(span));
                };
                if let Some(form) = self.form_name(*head, task.view) {
                    return self.resolve_a_form(task, form);
                }
                let run = self.reserve(&items);
                self.program.set(task.node, Node::Call(run));
                self.resolve_each(task, (&items, run));
                Ok(())
            }
        }
    }

    fn resolve_a_form(&mut self, task: Task, form: FormName) -> Result<(), Problem> {
        match form {
            FormName::Lambda => {
                let function = self.function(task.form)?;
                self.lambda(task, function)
            }
            FormName::If => self.branch(task),
            FormName::Cond => self.cond(task),
            FormName::Case => self.case(task),
            FormName::When => self.when(task, true),
            FormName::Unless => self.when(task, false),
            FormName::And => self.connect(task, (true, Node::And)),
            FormName::Or => self.connect(task, (false, Node::Or)),
            FormName::Let => self.let_form(task),
            FormName::LetInOrder => self.let_in_one_scope(task, false),
            FormName::LetRecursive => self.let_in_one_scope(task, true),
            FormName::Begin => {
                let parts = self.parts(task.form, (1, None))?;
                self.sequence(task, &parts)
            }
            FormName::Quote => {
                let parts = self.parts(task.form, (1, Some(1)))?;
                self.constant(task, parts.first().copied().unwrap_or(task.form))
            }
            FormName::Quasiquote => {
                let parts = self.parts(task.form, (1, Some(1)))?;
                self.resolve_each(
                    task.at_level(1),
                    (
                        &parts,
                        Run {
                            first: task.node,
                            count: 1,
                        },
                    ),
                );
                Ok(())
            }
            FormName::Guard => self.guard(task),
            FormName::Define => Err(self.misplaced(
                task.form,
                "`define` stands at the top of a file or at the start of a body",
            )),
            FormName::Load => Err(self.misplaced(
                task.form,
                "`load` is called while the files are loaded, at the top of a file",
            )),
            FormName::Else => Err(self.misplaced(
                task.form,
                "`else` stands in the last clause of `cond`, `case` or `guard`",
            )),
            FormName::Unquote | FormName::UnquoteSplicing => {
                Err(self.misplaced(task.form, "a comma stands inside a quasiquote"))
            }
        }
    }

    fn misplaced(&self, form: usize, rule: &str) -> Problem {
        Fault::new(Kind::NotAllowedHere, rule)
            .expecting("another place")
            .finding("this one")
            .at(self.span(form))
    }

    fn resolve_each(&mut self, task: Task, (forms, run): (&[usize], Run)) {
        for (form, node) in forms.iter().zip(run.first..) {
            self.tasks.push(Task {
                form: *form,
                node,
                name: None,
                ..task
            });
        }
    }

    fn sequence(&mut self, task: Task, forms: &[usize]) -> Result<(), Problem> {
        if forms.is_empty() {
            return Err(Fault::new(Kind::Arguments, "a body has no form")
                .expecting("at least one form after the definitions")
                .finding("none")
                .at(self.span(task.form)));
        }
        let run = if forms.len() == 1 {
            Run {
                first: task.node,
                count: 1,
            }
        } else {
            let run = self.reserve(forms);
            self.program.set(task.node, Node::Sequence(run));
            run
        };
        self.resolve_each(task, (forms, run));
        Ok(())
    }

    fn name(&mut self, task: Task, symbol: Symbol) -> Result<(), Problem> {
        let word = self.word(symbol);
        if is_a_property(&word) {
            self.program
                .set(task.node, Node::Constant(Value::Symbol(symbol)));
            return Ok(());
        }
        let node = match self.found(symbol, task.view) {
            Found::Local(node) => node,
            Found::Global(index) => Node::Global(index),
            Found::Language(Meaning::Native(index)) => Node::Constant(Value::Native(index)),
            Found::Language(Meaning::Offered(index)) => Node::Constant(Value::Offered(index)),
            Found::Language(Meaning::Form(_)) => {
                return Err(self.misplaced(
                    task.form,
                    &format!("`{word}` is a form and no value: it stands first in its parentheses"),
                ));
            }
            Found::Nothing if self.lost_definitions.contains(&symbol) => return Ok(()),
            Found::Nothing => return Err(self.unknown(task, &word)),
        };
        self.program.set(task.node, node);
        Ok(())
    }

    fn unknown(&self, task: Task, word: &str) -> Problem {
        let mut known: Vec<_> = self
            .program
            .definitions
            .iter()
            .map(|definition| self.word(definition.name))
            .collect();
        known.extend(
            self.names_seen_from(task.view)
                .into_iter()
                .map(|name| self.word(name)),
        );
        let hint = self.memory.language.hint_among(word, known);
        let nearest = hint.nearest();
        let (message, expected) = match hint {
            Hint::Nearest(name) => (
                format!("no name `{word}` is known; the nearest one is `{name}`"),
                format!("a known name such as `{name}`"),
            ),
            Hint::InsteadOfAnotherLisp(answer) => {
                (format!("no name `{word}` is known; use {answer}"), answer)
            }
            Hint::ToldOfAnotherLisp(statement) => (
                format!("no name `{word}` is known; {statement}"),
                "a known name".to_owned(),
            ),
            Hint::None => (
                format!("no name `{word}` is known"),
                "a known name".to_owned(),
            ),
        };
        Fault::new(Kind::UnknownName, message)
            .expecting(expected)
            .finding(format!("`{word}`"))
            .at(self.span(task.form))
            .nearest_to(nearest)
    }

    fn found(&self, symbol: Symbol, view: Option<View>) -> Found {
        if let Some(node) = self.local(symbol, view) {
            return Found::Local(node);
        }
        if let Some(meaning) = self.memory.language.meaning_of(symbol) {
            return Found::Language(meaning);
        }
        self.globals
            .get(&symbol)
            .map_or(Found::Nothing, |index| Found::Global(*index))
    }

    fn form_name(&self, form: usize, view: Option<View>) -> Option<FormName> {
        let Written::Symbol(symbol) = self.written(form) else {
            return None;
        };
        if let Found::Language(Meaning::Form(name)) = self.found(symbol, view) {
            Some(name)
        } else {
            None
        }
    }

    fn form_at_the_head(&self, form: usize, view: Option<View>) -> Option<FormName> {
        let is_a_list = self.written(form) == Written::List;
        let has_a_head = self.forms.get(form)?.end > form + 1;
        if is_a_list && has_a_head {
            self.form_name(form + 1, view)
        } else {
            None
        }
    }

    fn written(&self, form: usize) -> Written {
        self.forms
            .get(form)
            .map_or(Written::List, |form| form.written.clone())
    }

    fn span(&self, form: usize) -> Span {
        self.forms.get(form).map_or_default(|form| form.span)
    }

    fn word(&self, symbol: Symbol) -> String {
        self.memory.word(symbol).map_or_default(str::to_owned)
    }

    fn parts(
        &self,
        form: usize,
        (least, most): (usize, Option<usize>),
    ) -> Result<Vec<usize>, Problem> {
        let mut parts = children_of(&self.forms, form);
        if !parts.is_empty() {
            parts.remove(0);
        }
        if parts.len() >= least && most.is_none_or(|most| parts.len() <= most) {
            return Ok(parts);
        }
        let expected = match most {
            Some(most) if most == least => format!("{least} parts after the name"),
            Some(most) => format!("{least} to {most} parts after the name"),
            None => format!("at least {least} parts after the name"),
        };
        Err(
            Fault::new(Kind::Arguments, "this form has another count of parts")
                .expecting(expected)
                .finding(parts.len().to_string())
                .at(self.span(form)),
        )
    }

    fn reserve(&mut self, forms: &[usize]) -> Run {
        let first = self.program.nodes.len();
        for form in forms {
            self.program.reserve(self.span(*form));
        }
        Run {
            first,
            count: forms.len(),
        }
    }

    fn native(&self, native: Native) -> Result<Node, Fault> {
        let index = self.memory.language.index_of(native)?;
        Ok(Node::Constant(Value::Native(index)))
    }
}

fn twice(word: &str, first: &str) -> Fault {
    Fault::new(
        Kind::Duplicate,
        format!("`{word}` is defined twice, the first time at {first}"),
    )
    .expecting(format!("one definition of `{word}`"))
    .finding(format!("another one at {first}"))
}
