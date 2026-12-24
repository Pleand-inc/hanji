use std::collections::{HashMap, HashSet};

use crate::failure::{Fault, Kind, Problem};
use crate::names::{Symbol, is_a_property};
use crate::natives::FormName;
use crate::program::{Definition, Lambda, Node, Run};
use crate::reader::{Written, children_of};
use crate::resolver::{Resolver, Task, twice};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct View {
    scope: usize,
    visible: usize,
}

#[derive(Clone, Debug)]
pub struct Scope {
    parent: Option<View>,
    places: HashMap<Symbol, Vec<usize>>,
    first_binding: usize,
}

pub struct Function {
    needed: Vec<usize>,
    rest: Option<usize>,
    body: Vec<usize>,
}

pub enum Defined {
    Form(usize),
    Function(Function),
}

pub struct WrittenDefinition {
    pub name: usize,
    pub value: Defined,
}

impl Resolver {
    pub(super) fn definition(&self, form: usize) -> Result<WrittenDefinition, Problem> {
        let parts = self.parts(form, (2, None))?;
        let (Some(named), Some(value)) = (parts.first(), parts.get(1)) else {
            return Err(Fault::internal("a definition").at(self.span(form)));
        };
        let is_a_function = match self.written(*named) {
            Written::List | Written::Dotted => true,
            Written::Boolean(_) | Written::Number(_) | Written::Symbol(_) | Written::Text(_) => {
                false
            }
        };
        if !is_a_function {
            self.parts(form, (2, Some(2)))?;
            return Ok(WrittenDefinition {
                name: *named,
                value: Defined::Form(*value),
            });
        }
        let mut function = self.parameters(*named);
        if function.needed.is_empty() {
            return Err(self.no_name(*named));
        }
        let name = function.needed.remove(0);
        function.body = parts.get(1..).unwrap_or_default().to_vec();
        Ok(WrittenDefinition {
            name,
            value: Defined::Function(function),
        })
    }

    pub(super) fn function(&self, form: usize) -> Result<Function, Problem> {
        let parts = self.parts(form, (2, None))?;
        let named = parts.first().copied().unwrap_or(form);
        Ok(Function {
            body: parts.get(1..).unwrap_or_default().to_vec(),
            ..self.parameters(named)
        })
    }

    fn parameters(&self, form: usize) -> Function {
        let mut needed = children_of(&self.forms, form);
        let rest = match self.written(form) {
            Written::List => None,
            Written::Dotted => needed.pop(),
            Written::Boolean(_) | Written::Number(_) | Written::Symbol(_) | Written::Text(_) => {
                Some(form)
            }
        };
        Function {
            needed,
            rest,
            body: Vec::new(),
        }
    }

    fn no_name(&self, form: usize) -> Problem {
        Fault::new(Kind::Type, "a name is missing here")
            .expecting("a symbol without a colon at its start")
            .finding(self.kind_of_the_form(form))
            .at(self.span(form))
    }

    fn kind_of_the_form(&self, form: usize) -> String {
        match self.written(form) {
            Written::List | Written::Dotted => "a list".to_owned(),
            Written::Boolean(_) => "a boolean".to_owned(),
            Written::Number(number) => number.written(),
            Written::Text(_) => "a string".to_owned(),
            Written::Symbol(symbol) => format!("the name of a property `{}`", self.word(symbol)),
        }
    }

    pub(super) fn name_to_bind(&self, form: usize) -> Result<Symbol, Problem> {
        if let Written::Symbol(symbol) = self.written(form)
            && !is_a_property(&self.word(symbol))
        {
            Ok(symbol)
        } else {
            Err(self.no_name(form))
        }
    }

    pub(super) fn definition_of_a_name(&self, form: usize) -> Result<Definition, Problem> {
        Ok(Definition {
            name: self.name_to_bind(form)?,
            span: self.span(form),
        })
    }

    fn names_to_bind(&self, forms: &[usize]) -> Result<Vec<Definition>, Problem> {
        forms
            .iter()
            .map(|form| self.definition_of_a_name(*form))
            .collect()
    }

    fn names_bound_once(&self, forms: &[usize]) -> Result<Vec<Definition>, Problem> {
        let names = self.names_to_bind(forms)?;
        let mut seen = HashSet::new();
        for definition in &names {
            if !seen.insert(definition.name) {
                let first = names
                    .iter()
                    .find(|other| other.name == definition.name)
                    .map_or_default(|other| self.program.place(other.span).to_string());
                return Err(twice(&self.word(definition.name), &first).at(definition.span));
            }
        }
        Ok(names)
    }

    pub(super) fn open_scope(&mut self, parent: Option<View>, names: Vec<Definition>) -> View {
        let mut places: HashMap<Symbol, Vec<usize>> = HashMap::new();
        let visible = names.len();
        for (index, definition) in names.iter().enumerate() {
            places.entry(definition.name).or_default().push(index);
        }
        self.scopes.push(Scope {
            parent,
            places,
            first_binding: self.program.bindings.len(),
        });
        self.program.bindings.extend(names);
        View {
            scope: self.scopes.len() - 1,
            visible,
        }
    }

    pub(super) fn local(&self, symbol: Symbol, view: Option<View>) -> Option<Node> {
        let mut up = 0;
        let mut next = view;
        while let Some(view) = next {
            let scope = self.scopes.get(view.scope)?;
            let seen = scope.places.get(&symbol).and_then(|places| {
                let count = places.partition_point(|index| *index < view.visible);
                places.get(count.checked_sub(1)?).copied()
            });
            if let Some(index) = seen {
                return Some(Node::Local {
                    up,
                    index,
                    binding: scope.first_binding + index,
                });
            }
            up += 1;
            next = scope.parent;
        }
        None
    }

    pub(super) fn names_seen_from(&self, view: Option<View>) -> Vec<Symbol> {
        let mut names = Vec::new();
        let mut next = view.and_then(|view| self.scopes.get(view.scope));
        while let Some(scope) = next {
            names.extend(scope.places.keys().copied());
            next = scope.parent.and_then(|view| self.scopes.get(view.scope));
        }
        names
    }

    pub(super) fn lambda(&mut self, task: Task, function: Function) -> Result<(), Problem> {
        let mut parameters = function.needed.clone();
        parameters.extend(function.rest);
        let names = self.names_bound_once(&parameters)?;
        let view = self.open_scope(task.view, names);
        let body = self.program.reserve(self.span(task.form));
        self.program
            .set(task.node, Node::Lambda(self.program.lambdas.len()));
        self.program.lambdas.push(Lambda {
            needed: function.needed.len(),
            has_a_rest: function.rest.is_some(),
            body,
            name: task.name,
        });
        self.body(task.at_node(body).seen_from(Some(view)), function.body)
    }

    fn with_begins_opened(&self, forms: Vec<usize>, task: Task) -> Vec<usize> {
        let mut opened = Vec::new();
        let mut left = forms;
        left.reverse();
        while let Some(form) = left.pop() {
            let parts = children_of(&self.forms, form);
            if parts.len() > 1 && self.form_at_the_head(form, task.view) == Some(FormName::Begin) {
                left.extend(parts.into_iter().skip(1).rev());
            } else {
                opened.push(form);
            }
        }
        opened
    }

    pub(super) fn body(&mut self, task: Task, forms: Vec<usize>) -> Result<(), Problem> {
        let forms = self.with_begins_opened(forms, task);
        let count = forms
            .iter()
            .take_while(|form| self.form_at_the_head(**form, task.view) == Some(FormName::Define))
            .count();
        if count == 0 {
            return self.sequence(task, &forms);
        }
        let (defines, rest) = forms.split_at_checked(count).unwrap_or_default();
        if rest.is_empty() {
            return self.sequence(task, rest);
        }
        let definitions = defines
            .iter()
            .map(|form| self.definition(*form))
            .collect::<Result<Vec<_>, _>>()?;
        let forms_of_the_names: Vec<_> = definitions
            .iter()
            .map(|definition| definition.name)
            .collect();
        let names = self.names_bound_once(&forms_of_the_names)?;
        let view = Some(self.open_scope(task.view, names.clone()));
        let items = self.reserve(&forms);
        self.program.set(
            task.node,
            Node::Scope {
                slots: count,
                items,
            },
        );
        for (index, (definition, name)) in definitions.into_iter().zip(names).enumerate() {
            let value = self.program.reserve(name.span);
            self.program
                .set(items.first + index, Node::Set { index, value });
            let form = defines.get(index).copied().unwrap_or(task.form);
            self.resolve_what_is_defined(
                Task::new(form, value)
                    .seen_from(view)
                    .named(Some(name.name)),
                definition.value,
            )?;
        }
        let left = Run {
            first: items.first + count,
            count: rest.len(),
        };
        self.resolve_each(task.seen_from(view), (rest, left));
        Ok(())
    }

    fn pairs_of_names_and_values(&self, form: usize) -> Result<Vec<(usize, usize)>, Problem> {
        let malformed = |form: usize| {
            Fault::new(Kind::Type, "a list of names with their values is missing")
                .expecting("`((name value) ...)`")
                .finding(self.kind_of_the_form(form))
                .at(self.span(form))
        };
        if self.written(form) != Written::List {
            return Err(malformed(form));
        }
        children_of(&self.forms, form)
            .into_iter()
            .map(|pair| {
                let parts = children_of(&self.forms, pair);
                match (self.written(pair) == Written::List, parts.as_slice()) {
                    (true, [name, value]) => Ok((*name, *value)),
                    _ => Err(malformed(pair)),
                }
            })
            .collect()
    }

    pub(super) fn let_form(&mut self, task: Task) -> Result<(), Problem> {
        let mut parts = self.parts(task.form, (2, None))?;
        let first = parts.remove(0);
        if let Written::Symbol(_) = self.written(first) {
            let parts = self.parts(task.form, (3, None))?;
            return self.let_with_a_name(task, parts);
        }
        let pairs = self.pairs_of_names_and_values(first)?;
        let (names, values): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
        let bound = self.names_bound_once(&names)?;
        let run = self.reserve(&values);
        let body = self.program.reserve(self.span(task.form));
        self.program.set(task.node, Node::Let(run));
        for (index, (definition, value)) in bound.iter().zip(&values).enumerate() {
            self.tasks.push(
                Task::new(*value, run.first + index)
                    .seen_from(task.view)
                    .named(Some(definition.name)),
            );
        }
        let view = self.open_scope(task.view, bound);
        self.body(task.at_node(body).seen_from(Some(view)), parts)
    }

    fn let_with_a_name(&mut self, task: Task, mut parts: Vec<usize>) -> Result<(), Problem> {
        let name = parts.remove(0);
        let pairs = self.pairs_of_names_and_values(parts.remove(0))?;
        let (needed, values): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
        let bound = self.names_to_bind(&[name])?;
        let symbol = bound.first().map(|definition| definition.name);
        let view = self.open_scope(task.view, bound);

        let mut called = vec![name];
        called.extend(&values);
        let call = self.reserve(&called);
        self.program.set(task.node, Node::Call(call));
        self.resolve_each(task, (&values, call.after_the_first()));

        let items = self.reserve(&[name, name]);
        self.program
            .set(call.first, Node::Scope { slots: 1, items });
        let value = self.program.reserve(self.span(task.form));
        self.program.set(items.first, Node::Set { index: 0, value });
        self.tasks
            .push(Task::new(name, items.first + 1).seen_from(Some(view)));
        let function = Function {
            needed,
            rest: None,
            body: parts,
        };
        let inside = task.at_node(value).seen_from(Some(view)).named(symbol);
        self.lambda(inside, function)
    }

    pub(super) fn let_in_one_scope(
        &mut self,
        task: Task,
        is_recursive: bool,
    ) -> Result<(), Problem> {
        let mut parts = self.parts(task.form, (2, None))?;
        let pairs = self.pairs_of_names_and_values(parts.remove(0))?;
        let (names, values): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
        let bound = if is_recursive {
            self.names_bound_once(&names)?
        } else {
            self.names_to_bind(&names)?
        };
        let view = self.open_scope(task.view, bound.clone());
        let sets = self.reserve(&values);
        let body = self.program.reserve(self.span(task.form));
        let items = Run {
            first: sets.first,
            count: values.len() + 1,
        };
        self.program.set(
            task.node,
            Node::Scope {
                slots: values.len(),
                items,
            },
        );
        for (index, (definition, form)) in bound.iter().zip(values).enumerate() {
            let value = self.program.reserve(self.span(form));
            self.program
                .set(items.first + index, Node::Set { index, value });
            let visible = if is_recursive { view.visible } else { index };
            self.tasks.push(
                Task::new(form, value)
                    .seen_from(Some(View { visible, ..view }))
                    .named(Some(definition.name)),
            );
        }
        self.body(task.at_node(body).seen_from(Some(view)), parts)
    }
}
