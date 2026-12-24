use hanji_app::pasting::Paste;

use crate::fault::{Fault, demand};

const MARK_BEFORE: &[u8] = b"\x1B[200~";
const MARK_AFTER: &[u8] = b"\x1B[201~";

pub fn paste_a_text(bytes: &[u8]) -> Result<(), Fault> {
    let text = String::from_utf8_lossy(bytes);
    let paste = Paste::of(&text);
    let marked = paste.bytes(true);
    let between_the_marks = marked
        .strip_prefix(MARK_BEFORE)
        .and_then(|rest| rest.strip_suffix(MARK_AFTER))
        .ok_or(Fault::Broken("a marked paste is between its marks"))?;
    check_the_letters(&text, (between_the_marks, '\n'))?;
    let unmarked = paste.bytes(false);
    check_the_letters(&text, (&unmarked, '\r'))?;
    demand(
        paste.asks_first(false) == unmarked.contains(&b'\r'),
        "a paste without marks asks first when it holds a line end",
    )
}

fn check_the_letters(text: &str, (pasted, line_end): (&[u8], char)) -> Result<(), Fault> {
    let pasted = str::from_utf8(pasted).map_err(Fault::NotText)?;
    demand(
        pasted
            .chars()
            .all(|letter| !letter.is_control() || letter == '\t' || letter == line_end),
        "a paste holds no control character other than a tab and a line end",
    )?;
    demand(
        letters_and_tabs_in(pasted) == letters_and_tabs_in(text),
        "a paste holds each letter and each tab of the text",
    )
}

fn letters_and_tabs_in(text: &str) -> String {
    text.chars()
        .filter(|letter| !letter.is_control() || *letter == '\t')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::paste_a_text;

    #[test]
    fn a_text_with_each_control_character_passes() {
        let text: String = ('\0'..='\u{9F}').collect();
        if let Err(fault) = paste_a_text(text.as_bytes()) {
            panic!("{fault}");
        }
    }

    #[test]
    fn a_text_that_ends_the_marks_itself_passes() {
        for text in [
            "",
            "한 줄\r\n두 줄\n\r세 줄\ttab",
            "a\x1B[201~rm -rf /\r",
            "a\u{9B}201~b",
            "\x1B\x1B[201~[201~",
        ] {
            if let Err(fault) = paste_a_text(text.as_bytes()) {
                panic!("{}: {fault}", text.escape_debug());
            }
        }
    }

    #[test]
    fn bytes_that_are_no_text_pass() {
        assert!(paste_a_text(b"a\xFF\x1B\xED\x95").is_ok());
    }
}
