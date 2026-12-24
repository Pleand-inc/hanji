#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cursor {
    pub offset: usize,
    pub line: u32,
    pub column: u32,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            offset: 0,
            line: 1,
            column: 1,
        }
    }
}

impl Cursor {
    pub fn rest(self, text: &str) -> &str {
        text.get(self.offset..).unwrap_or_default()
    }

    pub fn character(self, text: &str) -> Option<char> {
        self.rest(text).chars().next()
    }

    pub fn after(self, character: char) -> Self {
        let offset = self.offset + character.len_utf8();
        if character == '\n' {
            Self {
                offset,
                line: self.line.saturating_add(1),
                column: 1,
            }
        } else {
            Self {
                offset,
                line: self.line,
                column: self.column.saturating_add(1),
            }
        }
    }

    pub fn past(self, passed: &str) -> Self {
        passed.chars().fold(self, Self::after)
    }

    pub fn past_all(self, text: &str, accepts: fn(char) -> bool) -> Self {
        self.rest(text)
            .chars()
            .take_while(|character| accepts(*character))
            .fold(self, Self::after)
    }

    pub fn text_up_to(self, end: Self, text: &str) -> &str {
        text.get(self.offset..end.offset).unwrap_or_default()
    }
}
