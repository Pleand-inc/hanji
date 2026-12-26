use std::ops::RangeInclusive;

use hanji_lisp::{Argument, Call, Data, Function, Kind, Span};

use crate::complaint::{Complaint, found, unknown};
use crate::definitions::lost;
use crate::numbers::{data_of, length_in};
use crate::pipe::shape::Size;
use crate::written_view::WrittenView;

const LETTERS_OF_A_NAME: RangeInclusive<usize> = 1..=80;
const POINTS_OF_A_SIDE: RangeInclusive<f32> = 1.0..=10_000.0;
const WIDTH: &str = ":width";
const HEIGHT: &str = ":height";

#[derive(Clone, PartialEq, Debug)]
pub enum Shows {
    Node { function: Function, size: Size },
    Window(WrittenView),
}

#[derive(Clone, PartialEq, Debug)]
pub struct DeclaredExample {
    pub name: String,
    pub shows: Shows,
    pub span: Span,
    pub(super) named_at: Span,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Sides {
    width: Option<f32>,
    height: Option<f32>,
}

fn property_in(argument: &Argument) -> Option<&str> {
    if let Data::Symbol(word) = &argument.data {
        Some(word.as_str()).filter(|word| word.starts_with(':'))
    } else {
        None
    }
}

pub(super) fn raise_each_side_to_a_point(call: &mut Call) {
    let least = POINTS_OF_A_SIDE.start();
    let mut is_a_side = false;
    for argument in &mut call.arguments {
        let is_under = |points: f32| (0.0..*least).contains(&points);
        if is_a_side && length_in(&argument.data).is_some_and(is_under) {
            argument.data = data_of(*least);
        }
        is_a_side = property_in(argument).is_some_and(|word| [WIDTH, HEIGHT].contains(&word));
    }
}

fn name_in(argument: &Argument) -> Result<String, Complaint> {
    if let Data::Text(name) = &argument.data
        && LETTERS_OF_A_NAME.contains(&name.chars().count())
        && !name.chars().any(char::is_control)
        && !name.starts_with('-')
    {
        return Ok(name.clone());
    }
    Err(Complaint::new(Kind::Value, "an example takes no such name")
        .expecting(
            "a string of 1 to 80 characters that does not begin with `-` and holds no line end \
             and no control character",
        )
        .finding(found(&argument.data))
        .at(argument.span))
}

impl Sides {
    fn take(&mut self, name: &Argument, value: Option<&Argument>) -> Result<(), Complaint> {
        let word = property_in(name).unwrap_or_default();
        let side = match word {
            WIDTH => &mut self.width,
            HEIGHT => &mut self.height,
            _ => {
                let known = [WIDTH, HEIGHT].map(str::to_owned);
                return Err(unknown("property of an example", (word, &known)).at(name.span));
            }
        };
        if side.is_some() {
            return Err(
                Complaint::new(Kind::Arguments, format!("`{word}` is given twice"))
                    .expecting(format!("`{word}` once"))
                    .finding("a second one")
                    .at(name.span),
            );
        }
        let value = value.ok_or_else(|| {
            Complaint::new(Kind::Arguments, format!("`{word}` has no value"))
                .expecting(format!("a value after `{word}`"))
                .finding("the end of the call")
                .at(name.span)
        })?;
        let points = length_in(&value.data).filter(|points| POINTS_OF_A_SIDE.contains(points));
        if points.is_none() {
            return Err(Complaint::new(
                Kind::Value,
                format!("`{word}` of an example takes no such value"),
            )
            .expecting("points from 1 to 10,000")
            .finding(found(&value.data))
            .at(value.span));
        }
        *side = points;
        Ok(())
    }

    fn size(self) -> Result<Size, Complaint> {
        let given = |name: &str, side: Option<f32>| {
            side.ok_or_else(|| {
                Complaint::new(Kind::Value, format!("an example has no `{name}`"))
                    .expecting(format!(
                        "`{name}` with points from 1 to 10,000 before the function"
                    ))
                    .finding(format!("no `{name}`"))
            })
        };
        Ok(Size {
            width: given(WIDTH, self.width)?,
            height: given(HEIGHT, self.height)?,
        })
    }
}

fn function_in(argument: Option<&Argument>) -> Result<Function, Complaint> {
    let Some(argument) = argument else {
        return Err(
            Complaint::new(Kind::Arguments, "an example has no function")
                .expecting("a function that takes the appearance after the sizes")
                .finding("the end of the call"),
        );
    };
    if let Data::Function(function) = argument.data {
        Ok(function)
    } else {
        Err(
            Complaint::new(Kind::Type, "an example is declared without a function")
                .expecting("a function that takes the appearance")
                .finding(found(&argument.data))
                .at(argument.span),
        )
    }
}

impl DeclaredExample {
    fn that_shows(call: &Call, shows: Shows) -> Result<Self, Complaint> {
        let name = call.arguments.first().ok_or_else(|| lost(call))?;
        Ok(Self {
            name: name_in(name)?,
            shows,
            span: call.span,
            named_at: name.span,
        })
    }

    pub fn of_a_node(call: &Call) -> Result<Self, Complaint> {
        let mut left = call.arguments.iter().skip(1).peekable();
        let mut sides = Sides::default();
        while let Some(name) = left.next_if(|argument| property_in(argument).is_some()) {
            sides.take(name, left.next())?;
        }
        let size = sides.size()?;
        let function = function_in(left.next())?;
        if let Some(more) = left.next() {
            return Err(
                Complaint::new(Kind::Arguments, "an example ends with its function")
                    .expecting("nothing after the function")
                    .finding(found(&more.data))
                    .at(more.span),
            );
        }
        Self::that_shows(call, Shows::Node { function, size })
    }

    pub fn of_the_window(call: &Call) -> Result<Self, Complaint> {
        let view = call.arguments.get(1).ok_or_else(|| lost(call))?;
        Self::that_shows(call, Shows::Window(WrittenView::of(&view.data)?))
    }
}
