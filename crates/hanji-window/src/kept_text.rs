use crate::said::Said;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Part {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Typed {
    pub said: Vec<Said>,
    pub forgotten: usize,
    pub selection: Part,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Composed {
    #[default]
    Nothing,
    NothingYet,
    Part(Part),
}

#[derive(Debug, Default)]
pub struct KeptText {
    units: Vec<u16>,
    selection: Part,
    composed: Composed,
    told_composition: String,
}

impl Part {
    fn within(self, length: usize) -> Self {
        let start = self.start.min(length);
        Self {
            start,
            end: self.end.min(length).max(start),
        }
    }

    fn length(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    fn joined_with(self, other: Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    fn moved_back(self, by: usize) -> Self {
        Self {
            start: self.start.saturating_sub(by),
            end: self.end.saturating_sub(by),
        }
    }
}

impl Composed {
    fn with(self, part: Part) -> Self {
        match self {
            Self::Nothing => Self::Nothing,
            Self::NothingYet => Self::Part(part),
            Self::Part(before) => Self::Part(before.joined_with(part)),
        }
    }
}

impl KeptText {
    pub fn begin_a_composition(&mut self) {
        self.composed = Composed::NothingYet;
    }

    pub fn complete_the_composition(&mut self) {
        self.composed = Composed::Nothing;
    }

    pub fn replace(&mut self, part: Part, units: Vec<u16>) {
        let part = part.within(self.units.len());
        let length = units.len();
        let grown = |end: usize| (end + length).saturating_sub(part.length());
        self.composed = match self.composed.with(part) {
            Composed::Part(composed) => Composed::Part(Part {
                end: grown(composed.end),
                ..composed
            }),
            Composed::Nothing | Composed::NothingYet => self.composed,
        };
        self.units.splice(part.start..part.end, units);
        let end = part.start + length;
        self.selection = Part { start: end, end };
    }

    pub fn select(&mut self, part: Part) {
        self.selection = part.within(self.units.len());
        if self.selection.length() > 0 {
            self.composed = self.composed.with(self.selection);
        }
    }

    #[must_use]
    pub fn selection(&self) -> Part {
        self.selection
    }

    #[must_use]
    pub fn units_in(&self, part: Part) -> Vec<u16> {
        let Part { start, end } = part.within(self.units.len());
        self.units.get(start..end).unwrap_or_default().to_vec()
    }

    pub fn take_what_was_typed(&mut self) -> Typed {
        match self.composed {
            Composed::Nothing => self.finish_until(self.units.len()),
            Composed::NothingYet => Typed {
                selection: self.selection,
                ..Typed::default()
            },
            Composed::Part(composed) => self.finish_until(composed.start),
        }
    }

    pub fn end_the_composition(&mut self) -> Typed {
        self.composed = Composed::Nothing;
        self.finish_until(self.units.len())
    }

    fn finish_until(&mut self, end: usize) -> Typed {
        let finished: Vec<u16> = self.units.drain(..end).collect();
        self.selection = self.selection.moved_back(end);
        if let Composed::Part(composed) = self.composed {
            self.composed = Composed::Part(composed.moved_back(end));
        }
        Typed {
            said: self.said_of(&String::from_utf16_lossy(&finished)),
            forgotten: end,
            selection: self.selection,
        }
    }

    fn said_of(&mut self, finished: &str) -> Vec<Said> {
        let mut said = Vec::new();
        let composition = String::from_utf16_lossy(&self.units);
        let begins_anew = !finished.is_empty() && !composition.is_empty();
        if !finished.is_empty() {
            said.push(Said::Text(finished.to_owned()));
        }
        if begins_anew || composition != self.told_composition {
            self.told_composition.clone_from(&composition);
            said.push(Said::Composition(composition));
        }
        said
    }
}
