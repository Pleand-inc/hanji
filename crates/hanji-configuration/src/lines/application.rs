use std::collections::{HashMap, HashSet};

use hanji_lisp::{Kind, Place};

use crate::complaint::Complaint;
use crate::definitions::duplicate;
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::{Act, MeantLine, Names, meaning_of};
use crate::lines::reading::lines_in;

type Judged = Result<MeantLine, Box<LeftOut>>;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct LinesJudgedAlone {
    judged: Vec<Judged>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct LinesTogether {
    judged: Vec<Judged>,
}

#[derive(Default)]
struct SetBefore {
    places: HashMap<String, Place>,
}

impl SetBefore {
    fn check(&self, line: &MeantLine) -> Result<(), Box<LeftOut>> {
        let what = line.what_it_sets();
        match self.places.get(&what) {
            Some(first) => Err(LeftOut::at(
                &line.named_at,
                duplicate(&what, [first.clone(), line.named_at.clone()]),
            )),
            None => Ok(()),
        }
    }

    fn keep(&mut self, line: &MeantLine) {
        let what = line.what_it_sets();
        self.places.insert(what, line.named_at.clone());
    }
}

fn check_that_a_look_may_hold(line: &MeantLine) -> Result<(), Box<LeftOut>> {
    let (place, found) = match &line.act {
        Act::SetsAToken { .. } | Act::SetsAColor { .. } => return Ok(()),
        Act::SetsAnOption { name, .. } => (&line.named_at, format!("the option `{name}`")),
        Act::Binds { .. } => (&line.starts_at, "`bind`".to_owned()),
        Act::Unbinds { .. } => (&line.starts_at, "`unbind`".to_owned()),
        Act::NamesALook { .. } => (&line.starts_at, "`look`".to_owned()),
    };
    Err(LeftOut::at(
        place,
        Complaint::new(
            Kind::NotAllowedHere,
            "a look sets tokens of the window and colours of the terminals, and nothing else",
        )
        .expecting("`set` with the name of a token or of a colour of the terminals")
        .finding(found),
    ))
}

impl LinesJudgedAlone {
    #[must_use]
    pub fn of((file, text): (&str, &str), names: &Names) -> Self {
        let lines = lines_in(file, text).into_iter();
        Self {
            judged: lines.map(|line| meaning_of(&line?, names)).collect(),
        }
    }

    #[must_use]
    pub fn of_a_file_that_is_not_taken(left_out: Box<LeftOut>) -> Self {
        Self {
            judged: vec![Err(left_out)],
        }
    }

    #[must_use]
    pub fn together(
        self,
        mut check: impl FnMut(&MeantLine) -> Result<(), Box<LeftOut>>,
    ) -> LinesTogether {
        let mut before = SetBefore::default();
        let mut set_once = |line: MeantLine| {
            before.check(&line)?;
            check(&line)?;
            before.keep(&line);
            Ok(line)
        };
        let lines = self.judged.into_iter();
        LinesTogether {
            judged: lines.map(|judged| set_once(judged?)).collect(),
        }
    }
}

impl LinesTogether {
    fn place_of_the_look(&self) -> Option<usize> {
        let is_a_look = |line: &MeantLine| matches!(line.act, Act::NamesALook { .. });
        self.judged
            .iter()
            .position(|judged| judged.as_ref().is_ok_and(is_a_look))
    }

    #[must_use]
    pub fn look(&self) -> Option<&str> {
        self.applied().find_map(|line| match &line.act {
            Act::NamesALook { name } => Some(name.as_str()),
            Act::SetsAnOption { .. }
            | Act::SetsAToken { .. }
            | Act::SetsAColor { .. }
            | Act::Binds { .. }
            | Act::Unbinds { .. } => None,
        })
    }

    #[must_use]
    pub fn over(
        mut self,
        look: LinesJudgedAlone,
        mut check: impl FnMut(&MeantLine) -> Result<(), Box<LeftOut>>,
    ) -> Self {
        let Some(place) = self.place_of_the_look() else {
            return self;
        };
        let set_by_the_file: HashSet<String> =
            self.applied().map(MeantLine::what_it_sets).collect();
        let stands_under_the_file = |judged: &Judged| {
            judged.as_ref().is_ok_and(|line| {
                check_that_a_look_may_hold(line).is_ok()
                    && set_by_the_file.contains(&line.what_it_sets())
            })
        };
        let lines = look.judged.into_iter();
        let left = LinesJudgedAlone {
            judged: lines
                .filter(|judged| !stands_under_the_file(judged))
                .collect(),
        };
        let of_the_look = left.together(|line| {
            check(line)?;
            check_that_a_look_may_hold(line)
        });
        let after_the_look = self.judged.split_off(place + 1);
        self.judged.extend(of_the_look.judged);
        self.judged.extend(after_the_look);
        self
    }

    pub fn applied(&self) -> impl Iterator<Item = &MeantLine> {
        self.judged.iter().filter_map(|judged| judged.as_ref().ok())
    }

    pub fn left_out(&self) -> impl Iterator<Item = &LeftOut> {
        let judged = self.judged.iter();
        judged.filter_map(|judged| judged.as_ref().err().map(Box::as_ref))
    }
}

#[must_use]
pub fn looks_named_in(text: &str) -> Vec<String> {
    let lines = LinesJudgedAlone::of(("", text), &Names::default());
    let named = lines.judged.into_iter().filter_map(|judged| match judged {
        Ok(MeantLine {
            act: Act::NamesALook { name },
            ..
        }) => Some(name),
        Ok(_) | Err(_) => None,
    });
    named.collect()
}
