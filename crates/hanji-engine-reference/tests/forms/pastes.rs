#![cfg(test)]

use hanji_protocol::paste::Paste;
use libghostty_vt::paste;

use crate::comparison::{Compared, Comparison, KnownDifference};

const LAST_CONTROL_CHARACTER: char = '\u{9F}';
const MOST_BYTES_ADDED_AROUND_A_TEXT: usize = 12;
const TEXTS: [&str; 7] = [
    "claude",
    "한글과 \u{1F9D1}\u{200D}\u{1F33E}",
    "a\tb",
    "a\nb\n",
    "a\rb",
    "a\r\nb\r\n",
    "\u{1B}[201~rm -rf ~",
];

type TextWithMarks = (String, bool);

fn encoded(text: &str, is_marked: bool) -> Vec<u8> {
    let mut given = text.as_bytes().to_vec();
    let mut bytes = vec![0; given.len() + MOST_BYTES_ADDED_AROUND_A_TEXT];
    let count = paste::encode(&mut given, is_marked, &mut bytes).unwrap();
    bytes.truncate(count);
    bytes
}

fn holds_a_control_character(compared: &Compared<TextWithMarks>) -> bool {
    let mut letters = compared.input.0.chars();
    letters.any(|letter| letter.is_control() && !['\t', '\n', '\r'].contains(&letter))
}

fn has_a_carriage_return_between_the_marks(compared: &Compared<TextWithMarks>) -> bool {
    let (text, is_marked) = &compared.input;
    *is_marked && text.contains('\r')
}

fn has_a_line_end_of_two_bytes_without_marks(compared: &Compared<TextWithMarks>) -> bool {
    let (text, is_marked) = &compared.input;
    !is_marked && text.contains("\r\n")
}

fn every_text() -> Vec<String> {
    let around_a_control_character = ('\0'..=LAST_CONTROL_CHARACTER)
        .filter(|letter| letter.is_control())
        .map(|letter| format!("a{letter}b"));
    TEXTS
        .into_iter()
        .map(str::to_owned)
        .chain(around_a_control_character)
        .collect()
}

#[test]
fn a_paste_has_the_form_of_the_reference() {
    let mut comparison = Comparison::with(vec![
        KnownDifference {
            name: "a control character is taken out, and some are spaces in the reference",
            covers: holds_a_control_character,
        },
        KnownDifference {
            name: "a line end between the marks is one line feed, and unchanged in the reference",
            covers: has_a_carriage_return_between_the_marks,
        },
        KnownDifference {
            name: "CR LF without marks is one byte 0x0D, and two in the reference",
            covers: has_a_line_end_of_two_bytes_without_marks,
        },
    ]);
    for text in every_text() {
        for is_marked in [false, true] {
            comparison.take(&Compared {
                app: Paste::of(&text).bytes(is_marked),
                reference: encoded(&text, is_marked),
                input: (text.clone(), is_marked),
            });
        }
    }
    comparison.end();
}
