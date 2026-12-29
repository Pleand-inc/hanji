use std::cmp::Ordering;

use hanji_configuration::pipe::elements::CellPlace;
use hanji_protocol::numbers::TerminalNumber;

use crate::contents::beyond::Run;
use crate::contents::text::{Position, Span};
use crate::contents::{Contents, Taken};
use crate::drawing::terminal::Selection;

const CLICKS_ON_A_WORD: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Selected {
    pub terminal: TerminalNumber,
    pub span: Span,
    anchor: Span,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Unit {
    Character,
    Word,
    Line,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Selecting {
    pub terminal: TerminalNumber,
    unit: Unit,
    pressed_at: Position,
    anchor: Span,
    goes_on_from_a_selection: bool,
    has_begun: bool,
}

impl Unit {
    fn selected_by(clicks: u8) -> Self {
        match clicks.cmp(&CLICKS_ON_A_WORD) {
            Ordering::Less => Self::Character,
            Ordering::Equal => Self::Word,
            Ordering::Greater => Self::Line,
        }
    }

    fn run(self) -> Option<Run> {
        match self {
            Self::Character => None,
            Self::Word => Some(Run::Word),
            Self::Line => Some(Run::Line),
        }
    }

    fn span_at(self, position: Position, contents: &Contents) -> Option<Span> {
        match self {
            Self::Character => Some(contents.character_at(position)),
            Self::Word => contents.word_around(position),
            Self::Line => contents.line_around(position),
        }
    }
}

#[must_use]
pub fn run_selected_by(clicks: u8) -> Option<Run> {
    Unit::selected_by(clicks).run()
}

impl Selecting {
    #[must_use]
    pub fn run(&self) -> Option<Run> {
        self.unit.run()
    }

    #[must_use]
    pub fn at(
        position: Position,
        clicks: u8,
        (terminal, contents): (TerminalNumber, &Contents),
    ) -> Option<Self> {
        let unit = Unit::selected_by(clicks);
        Some(Self {
            terminal,
            unit,
            pressed_at: position,
            anchor: unit.span_at(position, contents)?,
            goes_on_from_a_selection: false,
            has_begun: unit != Unit::Character,
        })
    }

    #[must_use]
    pub fn further(selected: Selected, position: Position) -> Self {
        Self {
            terminal: selected.terminal,
            unit: Unit::Character,
            pressed_at: position,
            anchor: selected.anchor,
            goes_on_from_a_selection: true,
            has_begun: true,
        }
    }

    #[must_use]
    pub fn over_the_text_of(self, taken: &Taken, contents: &Contents) -> Self {
        if self.goes_on_from_a_selection || !taken.changes_a_row_of(self.anchor) {
            return self;
        }
        let present = self.unit.span_at(self.pressed_at, contents);
        Self {
            anchor: present.unwrap_or_else(|| contents.character_at(self.pressed_at)),
            ..self
        }
    }

    pub fn to(&mut self, position: Position, contents: &Contents) -> Option<Selected> {
        self.has_begun |= position != self.pressed_at;
        if !self.has_begun {
            return None;
        }
        let reached = self
            .unit
            .span_at(position, contents)
            .unwrap_or_else(|| contents.character_at(position));
        Some(Selected {
            terminal: self.terminal,
            span: self.anchor.joined_with(reached),
            anchor: self.anchor,
        })
    }
}

impl Selected {
    #[must_use]
    pub fn keeps_its_rows_after(&self, taken: &Taken, contents: &Contents) -> bool {
        !taken.numbers_the_rows_anew && contents.holds_the_row_in_its_history(self.span.start.row)
    }

    #[must_use]
    pub fn keeps_its_text_after(&self, taken: &Taken) -> bool {
        !taken.changes_a_row_of(self.span)
    }

    #[must_use]
    pub fn in_view(&self, contents: &Contents) -> Option<Selection> {
        in_view(self.span, contents)
    }
}

#[must_use]
pub fn in_view(span: Span, contents: &Contents) -> Option<Selection> {
    let size = contents.size()?;
    let first = contents.first_row_in_view();
    let end = first + u64::from(size.rows);
    if span.end.row < first || span.start.row >= end {
        return None;
    }
    let place = |position: Position| {
        let row = u16::try_from(position.row.checked_sub(first)?).ok()?;
        (row < size.rows).then_some(CellPlace {
            row,
            column: position.column,
        })
    };
    Some(Selection {
        start: place(span.start).unwrap_or_default(),
        end: place(span.end).unwrap_or(CellPlace {
            row: size.rows.saturating_sub(1),
            column: size.columns,
        }),
    })
}
