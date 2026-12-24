use crate::cursor::Cursor;
use crate::failure::{Fault, Kind};

const MARKS_IN_A_SYMBOL: &str = "!$%&*/:<=>?^_~+-.@";
const WORDS_WITH_A_NUMBER_SIGN: [&str; 4] = ["#t", "#f", "#true", "#false"];
const ESCAPES: &str = "`\\n`, `\\t`, `\\\\`, `\\\"` or `\\x<hex>;`";
const NOTATIONS_OF_SCHEME_LEFT_OUT: [(&str, &str); 9] = [
    ("[", "`(`"),
    ("]", "`)`"),
    ("{", "`(`"),
    ("}", "`)`"),
    ("#(", "a list, as in `(list 1 2)`"),
    ("#\\", "a string of one character, as in `\"a\"`"),
    ("#|", "`;` at the start of each line of the comment"),
    ("#;", "`;` at the start of each line that is left out"),
    ("|", "a symbol without `|`"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Quote,
    Quasiquote,
    Unquote,
    UnquoteSplicing,
}

impl Mark {
    pub fn word(self) -> &'static str {
        match self {
            Self::Quote => "quote",
            Self::Quasiquote => "quasiquote",
            Self::Unquote => "unquote",
            Self::UnquoteSplicing => "unquote-splicing",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Shape {
    Open,
    Close,
    Mark(Mark),
    Word,
    Text(String),
    Comment,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Token {
    pub shape: Shape,
    pub from: Cursor,
    pub to: Cursor,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Misread {
    pub fault: Box<Fault>,
    pub from: Cursor,
    pub to: Cursor,
}

impl Misread {
    pub fn between(from: Cursor, to: Cursor, fault: Fault) -> Self {
        Self {
            fault: Box::new(fault),
            from,
            to,
        }
    }
}

fn is_no_line_end(character: char) -> bool {
    character != '\n'
}

fn is_in_a_symbol(character: char) -> bool {
    if character.is_ascii() {
        character.is_ascii_alphanumeric() || MARKS_IN_A_SYMBOL.contains(character)
    } else {
        !character.is_whitespace() && !character.is_control()
    }
}

fn is_in_a_word(character: char) -> bool {
    is_in_a_symbol(character) || character == '#'
}

fn token(shape: Shape, from: Cursor, to: Cursor) -> Token {
    Token { shape, from, to }
}

fn left_out(found: &str, instead: &str) -> Fault {
    Fault::new(
        Kind::Read,
        format!("`{found}` is no notation of this language; write {instead}"),
    )
    .expecting(instead)
    .finding(format!("`{found}`"))
}

fn misread_at(text: &str, from: Cursor) -> Misread {
    let rest = from.rest(text);
    let known = NOTATIONS_OF_SCHEME_LEFT_OUT
        .iter()
        .find(|(found, _)| rest.starts_with(found));
    if let Some((found, instead)) = known {
        return Misread::between(from, from.past(found), left_out(found, instead));
    }
    let to = from
        .character(text)
        .map_or(from, |character| from.after(character))
        .past_all(text, is_in_a_word);
    let fault = left_out(
        from.text_up_to(to, text),
        "a symbol, a string, a decimal number, `#t` or `#f`",
    );
    Misread::between(from, to, fault)
}

pub fn next_token(text: &str, from: Cursor) -> Option<Result<Token, Misread>> {
    let from = from.past_all(text, char::is_whitespace);
    let character = from.character(text)?;
    let next = from.after(character);
    let (shape, to) = match character {
        '(' => (Shape::Open, next),
        ')' => (Shape::Close, next),
        '\'' => (Shape::Mark(Mark::Quote), next),
        '`' => (Shape::Mark(Mark::Quasiquote), next),
        ',' if next.character(text) == Some('@') => {
            (Shape::Mark(Mark::UnquoteSplicing), next.after('@'))
        }
        ',' => (Shape::Mark(Mark::Unquote), next),
        ';' => (Shape::Comment, next.past_all(text, is_no_line_end)),
        '"' => return Some(string_from(text, from)),
        _ => return Some(word_from(text, from)),
    };
    Some(Ok(token(shape, from, to)))
}

fn word_from(text: &str, from: Cursor) -> Result<Token, Misread> {
    let to = from.past_all(text, is_in_a_word);
    let word = from.text_up_to(to, text);
    let is_ended = to
        .character(text)
        .is_none_or(|character| character.is_whitespace() || "()\";".contains(character));
    if word.is_empty() || (word.contains('#') && !WORDS_WITH_A_NUMBER_SIGN.contains(&word)) {
        return Err(misread_at(text, from));
    }
    if !is_ended {
        return Err(misread_at(text, to));
    }
    Ok(token(Shape::Word, from, to))
}

fn string_from(text: &str, from: Cursor) -> Result<Token, Misread> {
    let mut read = String::new();
    let mut cursor = from.after('"');
    while let Some(character) = cursor.character(text) {
        match character {
            '"' => return Ok(token(Shape::Text(read), from, cursor.after('"'))),
            '\\' => {
                let (escaped, next) = escape_at(text, cursor)?;
                read.push(escaped);
                cursor = next;
            }
            other => {
                read.push(other);
                cursor = cursor.after(other);
            }
        }
    }
    let fault = Fault::new(Kind::Read, "a string is not closed")
        .expecting("`\"` at the end of the string")
        .finding("the end of the file");
    Err(Misread::between(from, from.after('"'), fault))
}

fn escape_at(text: &str, from: Cursor) -> Result<(char, Cursor), Misread> {
    let letter = from.after('\\');
    let to = letter
        .character(text)
        .map_or(letter, |character| letter.after(character));
    match letter.character(text) {
        Some('n') => Ok(('\n', to)),
        Some('t') => Ok(('\t', to)),
        Some('\\') => Ok(('\\', to)),
        Some('"') => Ok(('"', to)),
        Some('x' | 'X') => scalar_at(text, from, to),
        Some(_) | None => {
            let fault = left_out(from.text_up_to(to, text), ESCAPES);
            Err(Misread::between(from, to, fault))
        }
    }
}

fn scalar_at(text: &str, from: Cursor, digits: Cursor) -> Result<(char, Cursor), Misread> {
    let end = digits.past_all(text, |character| character.is_ascii_hexdigit());
    let scalar = u32::from_str_radix(digits.text_up_to(end, text), 16)
        .ok()
        .and_then(char::from_u32);
    if let (Some(scalar), Some(';')) = (scalar, end.character(text)) {
        Ok((scalar, end.after(';')))
    } else {
        let fault = left_out(from.text_up_to(end, text), ESCAPES);
        Err(Misread::between(from, end, fault))
    }
}
