use crate::failure::{Fault, Kind, Problem};
use crate::natives::{FormName, Listing};
use crate::program::{Node, Run};
use crate::reader::{Written, children_of};
use crate::resolver::{Resolver, Task};
use crate::value::Value;

struct Branches {
    test: usize,
    then: usize,
    otherwise: usize,
}

impl Resolver {
    fn reserve_branches(&mut self, task: Task) -> Branches {
        let span = self.span(task.form);
        let branches = Branches {
            test: self.program.reserve(span),
            then: self.program.reserve(span),
            otherwise: self.program.reserve(span),
        };
        self.program.set(
            task.node,
            Node::If {
                test: branches.test,
                then: branches.then,
                otherwise: branches.otherwise,
            },
        );
        branches
    }

    fn resolve_one(&mut self, task: Task, form: usize) {
        self.tasks.push(Task {
            form,
            name: None,
            ..task
        });
    }

    pub(super) fn branch(&mut self, task: Task) -> Result<(), Problem> {
        let parts = self.parts(task.form, (2, Some(3)))?;
        let branches = self.reserve_branches(task);
        let nodes = [branches.test, branches.then, branches.otherwise];
        for (form, node) in parts.iter().zip(nodes) {
            self.resolve_one(task.at_node(node), *form);
        }
        Ok(())
    }

    pub(super) fn when(&mut self, task: Task, runs_when_true: bool) -> Result<(), Problem> {
        let mut parts = self.parts(task.form, (2, None))?;
        let test = parts.remove(0);
        let branches = self.reserve_branches(task);
        self.resolve_one(task.at_node(branches.test), test);
        let body = if runs_when_true {
            branches.then
        } else {
            branches.otherwise
        };
        self.sequence(task.at_node(body), &parts)
    }

    pub(super) fn connect(
        &mut self,
        task: Task,
        (value_of_none, connection): (bool, fn(Run) -> Node),
    ) -> Result<(), Problem> {
        let parts = self.parts(task.form, (0, None))?;
        if parts.is_empty() {
            self.program
                .set(task.node, Node::Constant(Value::Boolean(value_of_none)));
            return Ok(());
        }
        let run = self.reserve(&parts);
        self.program.set(task.node, connection(run));
        self.resolve_each(task, (&parts, run));
        Ok(())
    }

    pub(super) fn cond(&mut self, task: Task) -> Result<(), Problem> {
        let clauses = self.parts(task.form, (1, None))?;
        self.clauses(task, &clauses)?;
        Ok(())
    }

    fn parts_of_a_clause(&self, clause: usize) -> Result<Vec<usize>, Problem> {
        let parts = children_of(&self.forms, clause);
        if self.written(clause) == Written::List && !parts.is_empty() {
            return Ok(parts);
        }
        Err(Fault::new(Kind::Type, "a clause is missing here")
            .expecting("`(test body ...)`")
            .finding("another form")
            .at(self.span(clause)))
    }

    fn check_that_else_is_last(&self, clause: usize, clauses: &[usize]) -> Result<(), Problem> {
        if clauses.last() == Some(&clause) {
            Ok(())
        } else {
            Err(self.misplaced(clause, "a clause with `else` stands last"))
        }
    }

    fn clauses(&mut self, task: Task, clauses: &[usize]) -> Result<Option<usize>, Problem> {
        let mut node = task.node;
        for clause in clauses {
            let mut parts = self.parts_of_a_clause(*clause)?;
            let test = parts.remove(0);
            let here = Task {
                form: *clause,
                node,
                name: None,
                ..task
            };
            if self.form_name(test, task.view) == Some(FormName::Else) {
                self.check_that_else_is_last(*clause, clauses)?;
                self.sequence(here, &parts)?;
                return Ok(None);
            }
            if parts.is_empty() {
                let run = self.reserve(&[test, *clause]);
                self.program.set(node, Node::Or(run));
                self.resolve_one(here.at_node(run.first), test);
                node = run.first + 1;
            } else {
                let branches = self.reserve_branches(here);
                self.resolve_one(here.at_node(branches.test), test);
                self.sequence(here.at_node(branches.then), &parts)?;
                node = branches.otherwise;
            }
        }
        Ok(Some(node))
    }

    pub(super) fn case(&mut self, task: Task) -> Result<(), Problem> {
        let mut clauses = self.parts(task.form, (2, None))?;
        let key = clauses.remove(0);
        let run = self.reserve(&[key]);
        let mut node = self.program.reserve(self.span(task.form));
        self.program.set(task.node, Node::Let(run));
        self.resolve_one(task.at_node(run.first), key);
        let view = Some(self.open_scope(task.view, Vec::new()));
        for clause in &clauses {
            let mut parts = self.parts_of_a_clause(*clause)?;
            let values = parts.remove(0);
            let here = Task {
                form: *clause,
                node,
                view,
                name: None,
                ..task
            };
            if self.form_name(values, task.view) == Some(FormName::Else) {
                self.check_that_else_is_last(*clause, &clauses)?;
                return self.sequence(here, &parts);
            }
            let branches = self.reserve_branches(here);
            self.test_a_case(here.at_node(branches.test), values)?;
            self.sequence(here.at_node(branches.then), &parts)?;
            node = branches.otherwise;
        }
        Ok(())
    }

    fn test_a_case(&mut self, task: Task, values: usize) -> Result<(), Problem> {
        if self.written(values) != Written::List {
            return Err(
                Fault::new(Kind::Type, "a clause of `case` lists its values")
                    .expecting("`((value ...) body ...)`")
                    .finding("a value without parentheses")
                    .at(self.span(values)),
            );
        }
        let run = self.reserve(&[values, values, values]);
        let test = self.listing(task, Listing::Memq)?;
        self.program.set(task.node, Node::Call(run));
        self.program.set(run.first, test);
        self.program.set(
            run.first + 1,
            Node::Local {
                up: 0,
                index: 0,
                binding: 0,
            },
        );
        self.constant(task.at_node(run.first + 2), values)
    }

    pub(super) fn guard(&mut self, task: Task) -> Result<(), Problem> {
        let mut parts = self.parts(task.form, (2, None))?;
        let handler = parts.remove(0);
        let mut clauses = self.parts_of_a_clause(handler)?;
        let name = clauses.remove(0);
        let bound = self.definition_of_a_name(name)?;
        if clauses.is_empty() {
            return Err(Fault::new(Kind::Arguments, "a `guard` has no clause")
                .expecting("`(guard (name (test body ...) ...) body ...)`")
                .finding("no clause after the name")
                .at(self.span(handler)));
        }
        let span = self.span(task.form);
        let body = self.program.reserve(span);
        let handler = self.program.reserve(span);
        self.program.set(task.node, Node::Guard { body, handler });
        self.body(task.at_node(body), parts)?;
        let view = self.open_scope(task.view, vec![bound]);
        let left = self.clauses(task.at_node(handler).seen_from(Some(view)), &clauses)?;
        if let Some(node) = left {
            self.program.set(node, Node::RaiseAgain);
        }
        Ok(())
    }
}
