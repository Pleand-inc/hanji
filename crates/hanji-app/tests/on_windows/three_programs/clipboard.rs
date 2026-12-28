#![cfg(test)]

use std::thread;
use std::time::Duration;

use hanji_window::clipboard::bytes_of;
use winsafe::co;

use super::colors::ColorsOfTheWindow;
use super::person::{CMD, Person};
use super::picture::Picture;
use super::tab::Tab;
use crate::clipboard_of_windows::{alone_at_the_clipboard, held_open, holds_files, put, text_now};
use crate::copied_files::files_as_the_explorer_copies_them;
use crate::keyboard::ENTER;
use crate::stage::wait_until;

const V: u16 = 0x2F;
const COPIED: &str = "copied-by-a-drag";
const TEXT_BEFORE: &str = "copied-before";
const A_MOMENT: Duration = Duration::from_millis(50);
const LONGER_THAN_THE_TRIES: Duration = Duration::from_secs(2);
const PIXELS_OF_THE_FIRST_BUTTON: usize = 2_000;

fn put_a_text(text: &str) {
    put(&[(co::CF::UNICODETEXT, &bytes_of(text))]);
}

fn with_a_prompt(name: &str, test: impl FnOnce(&Person, &mut Tab)) {
    let mut person = Person::at_the_keyboard(name);
    let clipboard = alone_at_the_clipboard();
    let mut tab = person.opens_hanji();
    tab.until_it_shows_a_prompt();
    test(&person, &mut tab);
    drop(clipboard);
}

fn selects_the_printed_word(person: &Person, tab: &mut Tab) {
    person.types_the_line(&format!("echo {COPIED}"));
    tab.until_it_has_the_line(COPIED);
    let word = tab.cells_of_the_line(COPIED);
    person.drags(word.left_of_the_first(), word.right_of_the_last());
}

fn while_the_clipboard_is_held_for(time: Duration, act: impl FnOnce()) {
    let held = held_open();
    act();
    thread::sleep(time);
    drop(held);
}

fn asks_before_it_pastes(picture: &Picture) -> bool {
    ColorsOfTheWindow::of(picture).is_some_and(|colors| {
        let middle = picture.part(260..900, 150..500);
        let pixels = middle.iter().flatten();
        pixels.filter(|color| **color == colors.text).count() > PIXELS_OF_THE_FIRST_BUTTON
    })
}

#[test]
fn the_end_of_a_selection_makes_its_text_the_one_content_of_the_clipboard() {
    with_a_prompt("end-of-a-selection", |person, tab| {
        let files = files_as_the_explorer_copies_them(&[r"C:\work\b.txt"]);
        let text = bytes_of(TEXT_BEFORE);
        put(&[(co::CF::HDROP, &files), (co::CF::UNICODETEXT, &text)]);

        selects_the_printed_word(person, tab);

        wait_until("the selected text in the clipboard", || {
            text_now().as_deref() == Some(COPIED)
        });
        assert!(!holds_files());
    });
}

#[test]
fn a_selection_is_not_written_while_another_program_holds_the_clipboard_and_the_window_goes_on() {
    with_a_prompt("selection-while-held", |person, tab| {
        put_a_text(TEXT_BEFORE);

        while_the_clipboard_is_held_for(LONGER_THAN_THE_TRIES, || {
            selects_the_printed_word(person, tab);
        });

        assert_eq!(text_now().as_deref(), Some(TEXT_BEFORE));
        person.types_the_line("echo typed-after-it");
        tab.until_it_has_the_line("typed-after-it");
    });
}

#[test]
fn a_selection_is_written_after_another_program_held_the_clipboard_for_a_moment() {
    with_a_prompt("selection-after-a-moment", |person, tab| {
        put_a_text(TEXT_BEFORE);
        person.types_the_line(&format!("echo {COPIED}"));
        tab.until_it_has_the_line(COPIED);
        let word = tab.cells_of_the_line(COPIED);

        while_the_clipboard_is_held_for(A_MOMENT, || {
            person.drags(word.left_of_the_first(), word.right_of_the_last());
        });

        wait_until("the selected text in the clipboard", || {
            text_now().as_deref() == Some(COPIED)
        });
    });
}

#[test]
fn a_copied_line_is_pasted_at_the_prompt() {
    with_a_prompt("pasted-line", |person, tab| {
        put_a_text("echo pasted");

        person.strikes_with(CMD, V);

        tab.until_the_row_of_the_prompt("the pasted line", |row| row.ends_with(">echo pasted"));
    });
}

#[test]
fn two_copied_lines_run_after_the_question_is_confirmed() {
    with_a_prompt("pasted-lines", |person, tab| {
        put_a_text("echo one\r\necho two\r\n");

        person.strikes_with(CMD, V);
        person.until_the_window_shows("the question", asks_before_it_pastes);
        assert!(!tab.lines().concat().contains("one"));
        person.strikes_with(CMD, ENTER);

        tab.until_it_has_the_line("one");
        tab.until_it_has_the_line("two");
    });
}

#[test]
fn a_paste_takes_a_clipboard_that_is_held_for_a_moment_and_nothing_from_one_that_stays_held() {
    with_a_prompt("paste-while-held", |person, tab| {
        put_a_text("echo pasted");

        while_the_clipboard_is_held_for(LONGER_THAN_THE_TRIES, || person.strikes_with(CMD, V));
        person.types("rem ");
        while_the_clipboard_is_held_for(A_MOMENT, || person.strikes_with(CMD, V));

        tab.until_the_row_of_the_prompt("one paste", |row| row.ends_with(">rem echo pasted"));
    });
}

#[test]
fn copied_files_are_pasted_as_paths_that_cmd_reads() {
    for (name, files, pasted) in [
        (
            "pasted-files",
            [r"C:\work\a file.txt", r"C:\work\b.txt"],
            r#">"C:\work\a file.txt" C:\work\b.txt"#,
        ),
        (
            "pasted-signs",
            [r"C:\work\a&b.txt", r"C:\work\한글.txt"],
            r#">"C:\work\a&b.txt" C:\work\한글.txt"#,
        ),
    ] {
        with_a_prompt(name, |person, tab| {
            put(&[(co::CF::HDROP, &files_as_the_explorer_copies_them(&files))]);

            person.strikes_with(CMD, V);

            tab.until_the_row_of_the_prompt(pasted, |row| row.ends_with(pasted));
        });
    }
}
