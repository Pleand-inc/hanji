use std::fmt;

use crate::cursor::Cursor;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, PartialOrd, Ord)]
pub struct Span {
    pub(crate) file: usize,
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) end_line: u32,
    pub(crate) end_column: u32,
}

impl Span {
    pub(crate) fn between(file: usize, from: Cursor, to: Cursor) -> Self {
        Self {
            file,
            line: from.line,
            column: from.column,
            end_line: to.line,
            end_column: to.column,
        }
    }

    pub(crate) fn start_of_the_file(file: usize) -> Self {
        Self::between(file, Cursor::default(), Cursor::default())
    }

    pub(crate) fn up_to(self, end: Cursor) -> Self {
        Self {
            end_line: end.line,
            end_column: end.column,
            ..self
        }
    }

    pub(crate) fn in_one_of(self, files: &[String]) -> Place {
        Place {
            file: files.get(self.file).cloned().unwrap_or_default(),
            line: self.line,
            column: self.column,
            end_line: self.end_line,
            end_column: self.end_column,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Place {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_column: u32,
}

impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}:{}", self.file, self.line, self.column)
    }
}
