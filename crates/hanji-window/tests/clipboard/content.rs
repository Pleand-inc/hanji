#![cfg(test)]

use hanji_configuration::pipe::told::Clipboard;
use hanji_window::clipboard::{Content, bytes_of, files_in, text_in};

use super::copied_files::files_as_the_explorer_copies_them;

const MOST_BYTES: u32 = 1_000_000;
const BYTES_OF_THE_HEADER_OF_FILES: usize = 20;
const PLACE_OF_THE_MARK_OF_UTF_16: usize = 16;

fn text(text: &str) -> Content {
    Content {
        files: None,
        text: Some(bytes_of(text)),
    }
}

fn files(paths: &[&str]) -> Content {
    Content {
        files: Some(files_as_the_explorer_copies_them(paths)),
        text: None,
    }
}

fn answer_for_a_text_of(bytes: usize) -> Clipboard {
    text(&"a".repeat(bytes)).answer(MOST_BYTES)
}

#[test]
fn a_text_is_written_in_utf_16_with_a_zero_at_its_end() {
    assert_eq!(bytes_of("a한"), [0x61, 0x00, 0x5C, 0xD5, 0x00, 0x00]);
}

#[test]
fn a_written_text_is_read_as_it_was() {
    for text in ["", "echo one\r\necho two\r\n", "한글 😀"] {
        assert_eq!(text_in(&bytes_of(text)), text);
    }
}

#[test]
fn what_lies_behind_the_zero_of_a_text_is_left_out() {
    let bytes = [bytes_of("a"), bytes_of("b"), vec![0x63]].concat();
    assert_eq!(text_in(&bytes), "a");
}

#[test]
fn half_of_a_letter_is_read_as_the_sign_for_an_unknown_one() {
    assert_eq!(text_in(&[0x3D, 0xD8, 0x61, 0x00]), "\u{FFFD}a");
}

#[test]
fn each_file_is_read_with_its_path() {
    let paths = [r"C:\work\a file.txt", r"C:\work\한글.txt"];
    let bytes = [files_as_the_explorer_copies_them(&paths), bytes_of("c")].concat();
    assert_eq!(files_in(&bytes), paths);
}

#[test]
fn a_list_of_files_that_is_cut_holds_none() {
    let whole = files_as_the_explorer_copies_them(&[r"C:\work\b.txt"]);
    for end in [
        0,
        3,
        BYTES_OF_THE_HEADER_OF_FILES - 1,
        BYTES_OF_THE_HEADER_OF_FILES,
    ] {
        assert_eq!(files_in(&whole[..end]).len(), 0);
    }
}

#[test]
fn a_list_of_files_that_is_not_in_utf_16_holds_none() {
    let mut list = files_as_the_explorer_copies_them(&[r"C:\work\b.txt"]);
    list[PLACE_OF_THE_MARK_OF_UTF_16] = 0;
    assert_eq!(files_in(&list).len(), 0);
}

#[test]
fn files_are_answered_before_a_text_beside_them() {
    let content = Content {
        text: Some(bytes_of("a text")),
        ..files(&[r"C:\work\b.txt"])
    };
    let expected = Clipboard::Files(vec![r"C:\work\b.txt".to_owned()]);
    assert_eq!(content.answer(MOST_BYTES), expected);
}

#[test]
fn a_text_is_answered_where_the_list_of_files_is_empty() {
    let content = Content {
        text: Some(bytes_of("a text")),
        ..files(&[])
    };
    let expected = Clipboard::Text("a text".to_owned());
    assert_eq!(content.answer(MOST_BYTES), expected);
}

#[test]
fn a_text_is_answered_up_to_the_bytes_that_were_asked_for() {
    let whole = Clipboard::Text("a".repeat(1_000_000));
    assert_eq!(answer_for_a_text_of(1_000_000), whole);
    assert_eq!(answer_for_a_text_of(1_000_001), Clipboard::MoreThanAskedFor);
}

#[test]
fn a_text_is_measured_in_utf_8() {
    let content = text(&"한".repeat(400_000));
    assert_eq!(content.answer(MOST_BYTES), Clipboard::MoreThanAskedFor);
    assert_eq!(text("한").answer(3), Clipboard::Text("한".to_owned()));
}

#[test]
fn files_are_answered_up_to_the_bytes_that_were_asked_for() {
    let content = files(&[r"C:\a", r"C:\b"]);
    let both = Clipboard::Files(vec![r"C:\a".to_owned(), r"C:\b".to_owned()]);
    assert_eq!(content.answer(8), both);
    assert_eq!(content.answer(7), Clipboard::MoreThanAskedFor);
}

#[test]
fn more_files_than_a_message_lists_are_more_than_was_asked_for() {
    let content = files(&vec![r"C:\a"; 65_536]);
    assert_eq!(content.answer(MOST_BYTES), Clipboard::MoreThanAskedFor);
}

#[test]
fn a_clipboard_without_files_and_text_holds_neither() {
    let content = Content::default();
    assert_eq!(content.answer(MOST_BYTES), Clipboard::NeitherTextNorFiles);
}
