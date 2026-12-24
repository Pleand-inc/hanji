use std::collections::HashSet;

use crate::cursor::Cursor;
use crate::failure::{Fault, Kind, Problem};
use crate::lexer::{Mark, Misread, Shape, Token, next_token};
use crate::names::{Names, Symbol};
use crate::number::{Number, Reading, number_in, starts_as_a_number};
use crate::place::Span;

pub const MOST_PROBLEMS: usize = 100;
const DEEPEST_FORM: usize = 256;
const START_OF_A_FORM_ON_A_LINE: &str = "\n(";

#[derive(Clone, PartialEq, Debug)]
pub enum Written {
    List,
    Dotted,
    Boolean(bool),
    Number(Number),
    Symbol(Symbol),
    Text(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Form {
    pub written: Written,
    pub span: Span,
    pub end: usize,
}

pub fn children_of(forms: &[Form], form: usize) -> Vec<usize> {
    let end = forms.get(form).map_or(form, |form| form.end);
    let mut children = Vec::new();
    let mut child = form + 1;
    while child < end {
        children.push(child);
        child = forms.get(child).map_or(end, |form| form.end);
    }
    children
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tail {
    None,
    Awaited,
    Read,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Open {
    form: usize,
    from: Cursor,
    mark: Option<Mark>,
    items: usize,
    tail: Tail,
}

#[derive(Debug, Default)]
pub struct Reader {
    pub forms: Vec<Form>,
    pub names: Names,
    pub problems: Vec<Problem>,
    pub lost_definitions: HashSet<Symbol>,
    file: usize,
    open: Vec<Open>,
}

fn next_form_on_a_line(text: &str, from: Cursor) -> Option<Cursor> {
    let before = from.rest(text).find(START_OF_A_FORM_ON_A_LINE)? + 1;
    let passed = from.rest(text).get(..before)?;
    Some(from.past(passed))
}

fn text_and_what_is_no_text(bytes: Vec<u8>) -> (String, Option<Cursor>) {
    match String::from_utf8(bytes) {
        Ok(text) => (text, None),
        Err(failure) => {
            let valid = failure.utf8_error().valid_up_to();
            let whole = String::from_utf8_lossy(failure.as_bytes()).into_owned();
            let read = whole.get(..valid).unwrap_or_default();
            (read.to_owned(), Some(Cursor::default().past(read)))
        }
    }
}

impl Reader {
    pub fn new(names: Names) -> Self {
        Self {
            names,
            ..Self::default()
        }
    }

    pub fn read_file(&mut self, file: usize, bytes: Vec<u8>) -> Option<Vec<usize>> {
        self.file = file;
        let (text, broken) = text_and_what_is_no_text(bytes);
        if let Some(cursor) = broken {
            let fault = Fault::new(Kind::Read, "the file is no UTF-8 text")
                .expecting("text in UTF-8")
                .finding("a byte that is no part of a character");
            self.problems
                .push(fault.at(Span::between(file, cursor, cursor)));
            return None;
        }
        Some(self.read_text(&text))
    }

    pub fn read_text(&mut self, text: &str) -> Vec<usize> {
        let mut read = Vec::new();
        let mut next = Some(Cursor::default());
        while let Some(from) = next
            && self.problems.len() < MOST_PROBLEMS
        {
            let form = self.forms.len();
            self.open.clear();
            match self.read_a_form(text, from) {
                Ok(end) => {
                    if end.is_some() {
                        read.push(form);
                    }
                    next = end;
                }
                Err(misread) => {
                    self.keep_the_name_of(form);
                    self.forms.truncate(form);
                    next = next_form_on_a_line(text, misread.from);
                    let span = Span::between(self.file, misread.from, misread.to);
                    self.problems.push(misread.fault.at(span));
                }
            }
        }
        read
    }

    fn keep_the_name_of(&mut self, form: usize) {
        let written = |index: usize| self.forms.get(index).map(|form| &form.written);
        let Some(Written::Symbol(head)) = written(form + 1) else {
            return;
        };
        if self.names.word(*head) != Some("define") {
            return;
        }
        let name = match written(form + 2) {
            Some(Written::List | Written::Dotted) => written(form + 3),
            name => name,
        };
        if let Some(Written::Symbol(name)) = name {
            self.lost_definitions.insert(*name);
        }
    }

    fn read_a_form(&mut self, text: &str, from: Cursor) -> Result<Option<Cursor>, Misread> {
        let mut cursor = from;
        while let Some(token) = next_token(text, cursor) {
            let token = token?;
            cursor = token.to;
            let is_whole = match token.shape {
                Shape::Comment => false,
                Shape::Open => {
                    self.open_a_list(&token, None)?;
                    false
                }
                Shape::Mark(mark) => {
                    self.open_a_list(&token, Some(mark))?;
                    self.add(&token, |reader| reader.symbol(mark.word()))?;
                    false
                }
                Shape::Close => self.close_a_list(&token)?,
                Shape::Word if token.from.text_up_to(token.to, text) == "." => {
                    self.await_a_tail(&token)?;
                    false
                }
                Shape::Word => {
                    let word = token.from.text_up_to(token.to, text);
                    self.add(&token, |reader| reader.atom(word))?;
                    self.end_an_item(&token)?
                }
                Shape::Text(ref read) => {
                    self.add(&token, |_| Ok(Written::Text(read.clone())))?;
                    self.end_an_item(&token)?
                }
            };
            if is_whole {
                return Ok(Some(cursor));
            }
        }
        self.open
            .first()
            .map_or(Ok(None), |open| Err(not_closed(text, open)))
    }

    fn symbol(&mut self, word: &str) -> Result<Written, Fault> {
        self.names.add(word).map(Written::Symbol)
    }

    fn atom(&mut self, word: &str) -> Result<Written, Fault> {
        match word {
            "#t" | "#true" => return Ok(Written::Boolean(true)),
            "#f" | "#false" => return Ok(Written::Boolean(false)),
            _ => {}
        }
        match number_in(word) {
            Reading::Number(number) => Ok(Written::Number(number)),
            Reading::DoesNotFit => Err(Fault::new(
                Kind::Number,
                format!("the number {word} does not fit"),
            )
            .expecting("an integer of 64 bits or a finite decimal")
            .finding(word)),
            Reading::NotANumber if starts_as_a_number(word) => Err(Fault::new(
                Kind::Read,
                format!("`{word}` is neither a number nor a name"),
            )
            .expecting("an integer such as 3 or a decimal such as 0.5")
            .finding(format!("`{word}`"))),
            Reading::NotANumber => self.symbol(word),
        }
    }

    fn add(
        &mut self,
        token: &Token,
        written: impl FnOnce(&mut Self) -> Result<Written, Fault>,
    ) -> Result<(), Misread> {
        let written =
            written(self).map_err(|fault| Misread::between(token.from, token.to, fault))?;
        self.forms.push(Form {
            written,
            span: Span::between(self.file, token.from, token.to),
            end: self.forms.len() + 1,
        });
        Ok(())
    }

    fn open_a_list(&mut self, token: &Token, mark: Option<Mark>) -> Result<(), Misread> {
        if self.open.len() >= DEEPEST_FORM {
            let fault = Fault::new(
                Kind::Read,
                format!("forms nest more than {DEEPEST_FORM} deep"),
            )
            .expecting(format!("at most {DEEPEST_FORM} forms inside each other"))
            .finding("one more");
            return Err(Misread::between(token.from, token.to, fault));
        }
        self.open.push(Open {
            form: self.forms.len(),
            from: token.from,
            mark,
            items: 0,
            tail: Tail::None,
        });
        self.add(token, |_| Ok(Written::List))
    }

    fn close_a_list(&mut self, token: &Token) -> Result<bool, Misread> {
        let closed = self
            .open
            .pop_if(|open| open.mark.is_none() && open.tail != Tail::Awaited);
        let Some(closed) = closed else {
            let fault = self.fault_of_a_close();
            return Err(Misread::between(token.from, token.to, fault));
        };
        let end = self.forms.len();
        if let Some(form) = self.forms.get_mut(closed.form) {
            form.end = end;
            form.span = form.span.up_to(token.to);
            if closed.tail == Tail::Read {
                form.written = Written::Dotted;
            }
        }
        self.end_an_item(token)
    }

    fn fault_of_a_close(&self) -> Fault {
        if self.open.is_empty() {
            Fault::new(Kind::Read, "this `)` closes nothing")
                .expecting("a `(` before it")
                .finding("`)`")
        } else {
            Fault::new(Kind::Read, "a form is missing before this `)`")
                .expecting("a form")
                .finding("`)`")
        }
    }

    fn await_a_tail(&mut self, token: &Token) -> Result<(), Misread> {
        if let Some(open) = self.open.last_mut()
            && open.mark.is_none()
            && open.items > 0
            && open.tail == Tail::None
        {
            open.tail = Tail::Awaited;
            return Ok(());
        }
        Err(misplaced_dot(token))
    }

    fn end_an_item(&mut self, token: &Token) -> Result<bool, Misread> {
        let end = self.forms.len();
        while let Some(marked) = self.open.pop_if(|open| open.mark.is_some()) {
            if let Some(form) = self.forms.get_mut(marked.form) {
                form.end = end;
                form.span = form.span.up_to(token.to);
            }
        }
        let Some(open) = self.open.last_mut() else {
            return Ok(true);
        };
        open.items += 1;
        match open.tail {
            Tail::None => {}
            Tail::Awaited => open.tail = Tail::Read,
            Tail::Read => return Err(misplaced_dot(token)),
        }
        Ok(false)
    }
}

fn misplaced_dot(token: &Token) -> Misread {
    let fault = Fault::new(
        Kind::Read,
        "a dot stands before the last part of a pair alone",
    )
    .expecting("`(a . b)`")
    .finding("a dot or a form in another place");
    Misread::between(token.from, token.to, fault)
}

fn not_closed(text: &str, open: &Open) -> Misread {
    let (place, found) = next_form_on_a_line(text, open.from).map_or_else(
        || {
            (
                "the end of the file".to_owned(),
                "the end of the file".to_owned(),
            )
        },
        |next| {
            (
                format!("line {}", next.line),
                format!("the form that starts on line {}", next.line),
            )
        },
    );
    let missing = if open.mark.is_some() { "a form" } else { "`)`" };
    let fault = Fault::new(
        Kind::Read,
        format!(
            "the form that starts on line {} is not closed: {missing} is missing before {place}",
            open.from.line
        ),
    )
    .expecting(format!("{missing} before {place}"))
    .finding(found);
    Misread::between(open.from, open.from.after('('), fault)
}
