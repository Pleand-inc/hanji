use crate::data::Data;
use crate::failure::Failure;
use crate::names::Names;
use crate::number::Number;
use crate::place::Place;
use crate::reader::{Reader, Written, children_of};

#[derive(Clone, PartialEq, Debug)]
pub enum Read {
    Atom(Data),
    List(Vec<ReadForm>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct ReadForm {
    pub place: Place,
    pub read: Read,
}

impl ReadForm {
    #[must_use]
    pub fn forms(&self) -> &[Self] {
        match &self.read {
            Read::Atom(_) => &[],
            Read::List(forms) => forms,
        }
    }

    #[must_use]
    pub fn symbol(&self) -> Option<&str> {
        if let Read::Atom(Data::Symbol(word)) = &self.read {
            Some(word)
        } else {
            None
        }
    }
}

impl Reader {
    fn read_as(&self, form: usize, files: &[String]) -> Read {
        match self.forms.get(form).map(|form| &form.written) {
            Some(Written::Boolean(boolean)) => Read::Atom(Data::Boolean(*boolean)),
            Some(Written::Number(Number::Integer(integer))) => Read::Atom(Data::Integer(*integer)),
            Some(Written::Number(Number::Decimal(decimal))) => Read::Atom(Data::Decimal(*decimal)),
            Some(Written::Symbol(symbol)) => {
                let word = self.names.word(*symbol).unwrap_or_default();
                Read::Atom(Data::Symbol(word.to_owned()))
            }
            Some(Written::Text(text)) => Read::Atom(Data::Text(text.clone())),
            Some(Written::List | Written::Dotted) | None => {
                let inside = children_of(&self.forms, form).into_iter();
                Read::List(inside.map(|form| self.read_form(form, files)).collect())
            }
        }
    }

    fn read_form(&self, form: usize, files: &[String]) -> ReadForm {
        let span = self.forms.get(form).map_or_default(|form| form.span);
        ReadForm {
            place: span.in_one_of(files),
            read: self.read_as(form, files),
        }
    }
}

pub fn read_forms(file: &str, text: &str) -> Result<Vec<ReadForm>, Vec<Failure>> {
    let files = [file.to_owned()];
    let mut reader = Reader::new(Names::default());
    let forms = reader.read_text(text).into_iter();
    let read = forms.map(|form| reader.read_form(form, &files)).collect();
    if reader.problems.is_empty() {
        return Ok(read);
    }
    let problems = reader.problems.into_iter();
    Err(problems.map(|problem| problem.in_one_of(&files)).collect())
}
