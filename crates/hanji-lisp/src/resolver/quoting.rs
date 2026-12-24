use crate::failure::{Fault, Problem};
use crate::language::Meaning;
use crate::natives::{FormName, Listing, Native};
use crate::number::Number;
use crate::program::{Node, Run};
use crate::reader::{Written, children_of};
use crate::resolver::{Resolver, Task};
use crate::value::Value;

impl Resolver {
    pub(super) fn constant(&mut self, task: Task, form: usize) -> Result<(), Problem> {
        let value = self
            .datum(form)
            .map_err(|fault| fault.at(self.span(form)))?;
        self.program.set(task.node, Node::Constant(value));
        Ok(())
    }

    fn datum(&mut self, form: usize) -> Result<Value, Fault> {
        let end = self.forms.get(form).map_or(form, |form| form.end);
        let mut made = Vec::new();
        for index in (form..end).rev() {
            let value = match self.written(index) {
                Written::Boolean(boolean) => Value::Boolean(boolean),
                Written::Number(Number::Integer(integer)) => Value::Integer(integer),
                Written::Number(Number::Decimal(decimal)) => Value::Decimal(decimal),
                Written::Symbol(symbol) => Value::Symbol(symbol),
                Written::Text(text) => self.memory.make_text(text.len(), |_| Ok(text))?,
                Written::List => {
                    let items = self.last_made(&mut made, index);
                    self.memory.list(&items)?
                }
                Written::Dotted => {
                    let mut items = self.last_made(&mut made, index);
                    let rest = items.pop().unwrap_or(Value::Empty);
                    self.memory.list_before(&items, rest)?
                }
            };
            made.push(value);
        }
        made.pop().ok_or_else(|| Fault::internal("a datum"))
    }

    fn last_made(&self, made: &mut Vec<Value>, form: usize) -> Vec<Value> {
        let count = children_of(&self.forms, form).len();
        let mut items = made.split_off(made.len().saturating_sub(count));
        items.reverse();
        items
    }

    fn mark_of(&self, form: usize) -> Option<FormName> {
        let Written::Symbol(symbol) = self.written(form) else {
            return None;
        };
        if let Some(Meaning::Form(
            name @ (FormName::Quasiquote | FormName::Unquote | FormName::UnquoteSplicing),
        )) = self.memory.language.meaning_of(symbol)
        {
            Some(name)
        } else {
            None
        }
    }

    fn marked(&self, form: usize) -> Option<(FormName, usize)> {
        if self.written(form) != Written::List {
            return None;
        }
        let items = children_of(&self.forms, form);
        if let [head, inside] = items.as_slice() {
            Some((self.mark_of(*head)?, *inside))
        } else {
            None
        }
    }

    fn holds_a_mark(&self, form: usize) -> bool {
        let end = self.forms.get(form).map_or(form, |form| form.end);
        (form..end).any(|index| self.mark_of(index).is_some())
    }

    pub(super) fn template(&mut self, task: Task) -> Result<(), Problem> {
        let is_an_atom = children_of(&self.forms, task.form).is_empty();
        if is_an_atom || !self.holds_a_mark(task.form) {
            return self.constant(task, task.form);
        }
        match self.marked(task.form) {
            Some((FormName::Unquote, inside)) if task.level == 1 => {
                self.tasks.push(Task {
                    form: inside,
                    ..task.at_level(0)
                });
                Ok(())
            }
            Some((FormName::UnquoteSplicing, _)) if task.level == 1 => Err(self.misplaced(
                task.form,
                "`,@` stands inside a list, whose elements it adds",
            )),
            Some((FormName::Quasiquote, _)) => {
                self.template_of_a_list(task.at_level(task.level + 1))
            }
            Some(_) => self.template_of_a_list(task.at_level(task.level - 1)),
            None => self.template_of_a_list(task),
        }
    }

    fn template_of_a_list(&mut self, task: Task) -> Result<(), Problem> {
        let items = children_of(&self.forms, task.form);
        let is_dotted = self.written(task.form) == Written::Dotted;
        let adds_elements = task.level == 1
            && items
                .iter()
                .any(|item| self.element_added_by(*item).is_some());
        let is_joined = is_dotted || adds_elements;
        let list = self.listing(task, Listing::List)?;
        let append = self.listing(task, Listing::Append)?;
        let head = self.reserve(&[task.form]);
        let parts = self.reserve(&items);
        self.program
            .set(head.first, if is_joined { append } else { list });
        self.program.set(
            task.node,
            Node::Call(Run {
                first: head.first,
                count: items.len() + 1,
            }),
        );
        if !is_joined {
            self.resolve_each(task, (&items, parts));
            return Ok(());
        }
        for (index, (item, node)) in items.iter().zip(parts.first..).enumerate() {
            let here = task.at_node(node);
            if let Some(added) = self.element_added_by(*item).filter(|_| task.level == 1) {
                self.resolve_each(
                    here.at_level(0),
                    (
                        &[added],
                        Run {
                            first: node,
                            count: 1,
                        },
                    ),
                );
            } else if is_dotted && index + 1 == items.len() {
                self.tasks.push(Task {
                    form: *item,
                    ..here
                });
            } else {
                let call = self.reserve(&[*item, *item]);
                self.program.set(node, Node::Call(call));
                self.program.set(call.first, list);
                self.tasks.push(Task {
                    form: *item,
                    ..task.at_node(call.first + 1)
                });
            }
        }
        Ok(())
    }

    pub(super) fn listing(&self, task: Task, listing: Listing) -> Result<Node, Problem> {
        self.native(Native::Listing(listing))
            .map_err(|fault| fault.at(self.span(task.form)))
    }

    fn element_added_by(&self, item: usize) -> Option<usize> {
        match self.marked(item) {
            Some((FormName::UnquoteSplicing, inside)) => Some(inside),
            Some(_) | None => None,
        }
    }
}
