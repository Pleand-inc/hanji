use std::mem;

use hanji_lisp_rules::Purpose;

use crate::budget::{Budget, Limits};
use crate::configuration::Loading;
use crate::failure::{Failure, Fault, Kind, Problem};
use crate::language::Language;
use crate::memory::Memory;
use crate::place::Span;
use crate::reader::{MOST_PROBLEMS, Reader, Written, children_of};
use crate::resolver::Resolver;
use crate::store::World;

pub const MOST_BYTES_IN_A_FILE: usize = 1_048_576;
pub const MOST_BYTES_IN_ALL_FILES: usize = 4 * MOST_BYTES_IN_A_FILE;
pub const MOST_FILES: usize = 64;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Content {
    Bytes(Vec<u8>),
    TooLarge,
    Missing,
    NotRead(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Form(usize),
    Load { file: usize, span: Span },
}

#[derive(Clone, Debug)]
struct Source {
    name: String,
    asked_at: Span,
    items: Vec<Item>,
}

#[derive(Debug)]
pub struct Reading {
    language: Language,
    limits: Limits,
    reader: Reader,
    sources: Vec<Source>,
    at_the_end: Vec<String>,
    given: usize,
    bytes: usize,
    lacks_a_file: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Visit {
    file: usize,
    next: usize,
}

fn too_large(what: &str, limit: &str) -> Fault {
    Fault::new(Kind::Read, format!("{what} passes the limit of {limit}"))
        .expecting(format!("at most {limit}"))
        .finding("more")
}

fn name_inside_the_folder(path: &str) -> Option<String> {
    let leaves_the_folder = path.starts_with('/') || path.split('/').any(|part| part == "..");
    let parts: Vec<_> = path
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if leaves_the_folder || parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

impl Reading {
    #[must_use]
    pub fn starting_at(language: &Language, file: &str) -> Self {
        Self {
            language: language.clone(),
            limits: Limits::of(Purpose::Loading),
            reader: Reader::new(language.names_to_begin_with()),
            sources: vec![Source {
                name: file.to_owned(),
                asked_at: Span::start_of_the_file(0),
                items: Vec::new(),
            }],
            at_the_end: Vec::new(),
            given: 0,
            bytes: 0,
            lacks_a_file: false,
        }
    }

    #[must_use]
    pub fn ending_with(mut self, file: &str) -> Self {
        self.at_the_end.push(file.to_owned());
        self
    }

    #[must_use]
    pub fn within(self, limits: Limits) -> Self {
        Self { limits, ..self }
    }

    #[must_use]
    pub fn wanted(&self) -> Option<&str> {
        self.sources
            .get(self.given)
            .map(|source| source.name.as_str())
    }

    #[must_use]
    pub fn files(&self) -> Vec<String> {
        self.sources
            .iter()
            .map(|source| source.name.clone())
            .collect()
    }

    pub fn give(&mut self, content: Content) {
        let file = self.given;
        let Some(source) = self.sources.get(file) else {
            return;
        };
        self.given += 1;
        let asked_at = source.asked_at;
        let name = source.name.clone();
        match content {
            Content::Bytes(bytes) if bytes.len() > MOST_BYTES_IN_A_FILE => {
                self.refuse_a_large_file(file);
            }
            Content::Bytes(bytes) => self.read((file, asked_at), bytes),
            Content::TooLarge => self.refuse_a_large_file(file),
            Content::Missing => self.lack(asked_at, &format!("the file {name} does not exist")),
            Content::NotRead(cause) => {
                self.lack(asked_at, &format!("the file {name} was not read: {cause}"));
            }
        }
    }

    fn refuse_a_large_file(&mut self, file: usize) {
        self.lacks_a_file = true;
        let fault = too_large("the file", "1 MiB in one file");
        self.report(fault.at(Span::start_of_the_file(file)));
    }

    fn lack(&mut self, asked_at: Span, message: &str) {
        self.lacks_a_file = true;
        self.report(
            Fault::new(Kind::File, message)
                .expecting("a file of the configuration that can be read")
                .finding("none")
                .at(asked_at),
        );
    }

    fn report(&mut self, problem: Problem) {
        self.reader.problems.push(problem);
    }

    fn read(&mut self, (file, asked_at): (usize, Span), bytes: Vec<u8>) {
        self.bytes = self.bytes.saturating_add(bytes.len());
        if self.bytes > MOST_BYTES_IN_ALL_FILES {
            self.lacks_a_file = true;
            self.report(too_large("the configuration", "4 MiB in all files").at(asked_at));
            return;
        }
        let Some(forms) = self.reader.read_file(file, bytes) else {
            self.lacks_a_file = true;
            return;
        };
        let mut items = Vec::new();
        for form in self.with_begins_opened(forms) {
            match self.load_in(form) {
                Ok(Some(item)) => items.push(item),
                Ok(None) => items.push(Item::Form(form)),
                Err(problem) => {
                    self.lacks_a_file = true;
                    self.report(problem);
                }
            }
        }
        for last in mem::take(&mut self.at_the_end) {
            let span = Span::start_of_the_file(self.sources.len());
            match self.source_named(last, span) {
                Ok(file) => items.push(Item::Load { file, span }),
                Err(problem) => {
                    self.lacks_a_file = true;
                    self.report(Problem {
                        span: asked_at,
                        ..problem
                    });
                }
            }
        }
        if let Some(source) = self.sources.get_mut(file) {
            source.items = items;
        }
    }

    fn source_named(&mut self, name: String, asked_at: Span) -> Result<usize, Problem> {
        let known = self.sources.iter().position(|source| source.name == name);
        if let Some(file) = known {
            return Ok(file);
        }
        if self.sources.len() >= MOST_FILES {
            return Err(too_large("the configuration", "64 files").at(asked_at));
        }
        self.sources.push(Source {
            name,
            asked_at,
            items: Vec::new(),
        });
        Ok(self.sources.len() - 1)
    }

    fn word_at_the_head(&self, form: usize) -> Option<&str> {
        let is_a_list = self.reader.forms.get(form)?.written == Written::List;
        let head = *children_of(&self.reader.forms, form).first()?;
        match (is_a_list, &self.reader.forms.get(head)?.written) {
            (true, Written::Symbol(symbol)) => self.reader.names.word(*symbol),
            _ => None,
        }
    }

    fn with_begins_opened(&self, forms: Vec<usize>) -> Vec<usize> {
        let mut opened = Vec::new();
        let mut left = forms;
        left.reverse();
        while let Some(form) = left.pop() {
            if self.word_at_the_head(form) == Some("begin") {
                let parts = children_of(&self.reader.forms, form);
                left.extend(parts.into_iter().skip(1).rev());
            } else {
                opened.push(form);
            }
        }
        opened
    }

    fn load_in(&mut self, form: usize) -> Result<Option<Item>, Problem> {
        if self.word_at_the_head(form) != Some("load") {
            return Ok(None);
        }
        let parts = children_of(&self.reader.forms, form);
        let span = self.span(form);
        let [_, path] = parts.as_slice() else {
            return Err(Fault::new(Kind::Arguments, "`load` takes one path")
                .expecting("`(load \"path\")`")
                .finding(format!("{} parts after the name", parts.len() - 1))
                .at(span));
        };
        let at_the_path = self.span(*path);
        let Some(Written::Text(written)) = self.reader.forms.get(*path).map(|form| &form.written)
        else {
            return Err(
                Fault::new(Kind::Type, "the path of `load` is written as a string")
                    .expecting("a string such as \"keys.scm\"")
                    .finding("another form")
                    .at(at_the_path),
            );
        };
        let Some(name) = name_inside_the_folder(written) else {
            return Err(Fault::new(
                Kind::Value,
                "the path leaves the folder of the configuration",
            )
            .expecting("a path inside the folder, without `/` at its start and without `..`")
            .finding(format!("\"{written}\""))
            .at(at_the_path));
        };
        let file = self.source_named(name, span)?;
        Ok(Some(Item::Load { file, span }))
    }

    fn span(&self, form: usize) -> Span {
        self.reader.forms.get(form).map_or_default(|form| form.span)
    }

    fn forms_in_order(&mut self) -> Vec<usize> {
        let mut forms = Vec::new();
        let mut finished = vec![false; self.sources.len()];
        let mut open = vec![Visit { file: 0, next: 0 }];
        while let Some(visit) = open.last_mut() {
            let item = self
                .sources
                .get(visit.file)
                .and_then(|source| source.items.get(visit.next))
                .copied();
            visit.next += 1;
            match item {
                Some(Item::Form(form)) => forms.push(form),
                Some(Item::Load { file, span }) => {
                    if let Some(first) = open.iter().position(|visit| visit.file == file) {
                        let circle = open.get(first..).unwrap_or_default().to_vec();
                        self.report(self.fault_of_a_circle(&circle).at(span));
                    } else if finished.get(file) == Some(&false) {
                        open.push(Visit { file, next: 0 });
                    }
                }
                None => {
                    if let Some(is_finished) = finished.get_mut(visit.file) {
                        *is_finished = true;
                    }
                    open.pop();
                }
            }
        }
        forms
    }

    fn fault_of_a_circle(&self, circle: &[Visit]) -> Fault {
        let names: Vec<_> = circle
            .iter()
            .chain(circle.first())
            .filter_map(|visit| self.sources.get(visit.file))
            .map(|source| source.name.as_str())
            .collect();
        let circle = names.join(" loads ");
        Fault::new(Kind::File, format!("a file loads itself: {circle}"))
            .expecting("files that do not load each other in a circle")
            .finding(circle)
    }

    pub fn end(mut self) -> Result<Loading, Vec<Failure>> {
        while self.wanted().is_some() {
            self.give(Content::Missing);
        }
        let in_order = self.forms_in_order();
        let files = self.files();
        let mut own = World::to_keep();
        own.names = self.reader.names;
        let memory = Memory {
            kept: World::default(),
            own,
            budget: Budget::new(self.limits),
            language: self.language,
        };
        let mut resolver = Resolver::new(memory, files);
        resolver.forms = self.reader.forms;
        resolver.lost_definitions = self.reader.lost_definitions;
        resolver.resolve_all(&in_order);
        let lacks_a_file = self.lacks_a_file;
        let mut problems = self.reader.problems;
        problems.extend(
            resolver
                .problems
                .into_iter()
                .filter(|problem| !lacks_a_file || problem.kind != Kind::UnknownName),
        );
        if problems.is_empty() {
            return Ok(Loading::of(resolver.program, resolver.memory));
        }
        problems.sort_by_key(|problem| problem.span);
        problems.truncate(MOST_PROBLEMS);
        Err(problems
            .into_iter()
            .map(|problem| problem.in_one_of(&resolver.program.files))
            .collect())
    }
}
