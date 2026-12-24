use crate::cursor::Cursor;
use crate::failure::Failure;
use crate::lexer::{Mark, Shape, Token, next_token};
use crate::reader::Reader;

const WIDTH_OF_A_BODY: usize = 2;
const WIDTH_OF_A_PARENTHESIS: usize = 1;
const FORMS_WITH_A_BODY: [&str; 10] = [
    "define", "lambda", "let", "let*", "letrec", "when", "unless", "begin", "guard", "case",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Level {
    column: usize,
    line: usize,
    is_data: bool,
    has_a_body: bool,
    is_a_call: bool,
    items: usize,
    first_argument: Option<usize>,
}

impl Level {
    fn indentation(self) -> usize {
        if self.has_a_body {
            self.column + WIDTH_OF_A_BODY
        } else {
            self.first_argument
                .unwrap_or(self.column + WIDTH_OF_A_PARENTHESIS)
        }
    }
}

#[derive(Default)]
struct Page {
    text: String,
    line: usize,
    column: usize,
    levels: Vec<Level>,
    marked: Option<(usize, bool)>,
}

impl Page {
    fn write(&mut self, text: &str) {
        for character in text.chars() {
            if character == '\n' {
                self.line += 1;
                self.column = 0;
            } else {
                self.column += 1;
            }
        }
        self.text.push_str(text);
    }

    fn begin_a_line(&mut self) {
        let indentation = match (self.marked, self.levels.last()) {
            (Some((column, _)), _) => column,
            (None, Some(level)) => level.indentation(),
            (None, None) => 0,
        };
        self.write(&" ".repeat(indentation));
    }

    fn is_inside_data(&self) -> bool {
        self.marked.map_or_else(
            || self.levels.last().is_some_and(|level| level.is_data),
            |(_, is_data)| is_data,
        )
    }

    fn count_an_item(&mut self, word: Option<&str>) {
        if self.marked.is_some() {
            return;
        }
        let (line, column) = (self.line, self.column);
        let Some(level) = self.levels.last_mut() else {
            return;
        };
        level.items += 1;
        if level.items == 1 {
            level.is_a_call = !level.is_data && word.is_some();
            level.has_a_body =
                level.is_a_call && word.is_some_and(|word| FORMS_WITH_A_BODY.contains(&word));
        } else if level.items == 2 && level.is_a_call && level.line == line {
            level.first_argument = Some(column);
        }
    }

    fn add(&mut self, token: &Token, written: &str) {
        match token.shape {
            Shape::Comment => self.write(written.trim_end()),
            Shape::Open => {
                self.count_an_item(None);
                self.levels.push(Level {
                    column: self.column,
                    line: self.line,
                    is_data: self.is_inside_data(),
                    has_a_body: false,
                    is_a_call: false,
                    items: 0,
                    first_argument: None,
                });
                self.marked = None;
                self.write(written);
            }
            Shape::Mark(mark) => {
                self.count_an_item(None);
                self.write(written);
                let is_data = match mark {
                    Mark::Quote | Mark::Quasiquote => true,
                    Mark::Unquote | Mark::UnquoteSplicing => false,
                };
                self.marked = Some((self.column, is_data));
            }
            Shape::Close => {
                self.write(written);
                self.levels.pop();
                self.marked = None;
            }
            Shape::Word => {
                self.count_an_item(Some(written));
                self.write(written);
                self.marked = None;
            }
            Shape::Text(_) => {
                self.count_an_item(None);
                self.write(written);
                self.marked = None;
            }
        }
    }
}

pub fn formatted(file: &str, text: &str) -> Result<String, Box<Failure>> {
    let mut reader = Reader::default();
    reader.read_text(text);
    if let Some(problem) = reader.problems.into_iter().next() {
        return Err(Box::new(problem.in_one_of(&[file.to_owned()])));
    }
    let mut page = Page::default();
    let mut end = Cursor::default();
    while let Some(Ok(token)) = next_token(text, end) {
        let lines = token.from.line - end.line;
        let is_the_first = page.text.is_empty();
        if lines > 0 || is_the_first {
            let kept = lines.min(if is_the_first { 1 } else { 2 });
            for _line in 0..kept {
                page.write("\n");
            }
            page.begin_a_line();
        } else {
            page.write(end.text_up_to(token.from, text));
        }
        page.add(&token, token.from.text_up_to(token.to, text));
        end = token.to;
    }
    if !page.text.is_empty() {
        page.write("\n");
    }
    Ok(page.text)
}
