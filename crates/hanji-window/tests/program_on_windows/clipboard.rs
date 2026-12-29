#![cfg(test)]

use std::thread;
use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::{FontOrder, Order};
use hanji_configuration::pipe::told::{Clipboard, Told};
use hanji_window::clipboard::bytes_of;
use winsafe::co;

use super::clipboard_of_windows::{alone_at_the_clipboard, held_open, holds_files, put, text_now};
use super::copied_files::files_as_the_explorer_copies_them;
use super::orders::send;
use super::stage::Stage;

const FILE: &str = r"C:\work\b.txt";
const A_MOMENT: Duration = Duration::from_millis(50);
const LONGER_THAN_THE_TRIES: Duration = Duration::from_secs(2);

fn with_the_clipboard(name: &str, test: impl FnOnce(&Stage)) {
    let clipboard = alone_at_the_clipboard();
    let stage = Stage::open(name);
    stage.last_state(|state| state.is_visible);
    test(&stage);
    drop(stage);
    clipboard.unlock().unwrap();
}

fn order_to_write(stage: &Stage, (number, text): (u32, &str)) {
    let text = text.to_owned();
    send(stage, &Order::WriteTheClipboard { number, text });
}

fn is_written(stage: &Stage, awaited: u32) -> bool {
    stage.last_told(|told| {
        let Told::ClipboardWritten(answer) = told else {
            return None;
        };
        (answer.number == awaited).then_some(answer.is_done)
    })
}

fn order_to_read(stage: &Stage, question: u32) {
    let order = Order::ReadTheClipboard {
        question,
        most_bytes: 1_000_000,
    };
    send(stage, &order);
}

fn answer_to(stage: &Stage, awaited: u32) -> Clipboard {
    stage.last_told(|told| {
        let Told::Clipboard { question, holds } = told else {
            return None;
        };
        (question == awaited).then_some(holds)
    })
}

fn put_a_text(text: &str) {
    put(&[(co::CF::UNICODETEXT, &bytes_of(text))]);
}

fn put_a_file_and_a_text() {
    let files = files_as_the_explorer_copies_them(&[FILE]);
    let text = bytes_of("a text beside it");
    put(&[(co::CF::HDROP, &files), (co::CF::UNICODETEXT, &text)]);
}

fn put_a_picture_of_one_pixel() {
    let size_of_the_header = 40;
    let one_plane_of_32_bits = 0x0020_0001;
    let numbers: [u32; 11] = [
        size_of_the_header,
        1,
        1,
        one_plane_of_32_bits,
        0,
        4,
        0,
        0,
        0,
        0,
        0x00FF_FFFF,
    ];
    put(&[(co::CF::DIB, &numbers.map(u32::to_le_bytes).concat())]);
}

fn held_for_a_moment_after(send_the_order: impl FnOnce()) {
    let clipboard = held_open();
    send_the_order();
    thread::sleep(A_MOMENT);
    drop(clipboard);
}

#[test]
fn a_written_text_is_the_one_content_of_the_clipboard_and_is_told_as_written() {
    with_the_clipboard("writes", |stage| {
        put_a_file_and_a_text();
        order_to_write(stage, (70_000, "copied-by-a-drag 한글"));
        assert!(is_written(stage, 70_000));
        assert_eq!(text_now().as_deref(), Some("copied-by-a-drag 한글"));
        assert!(!holds_files());
    });
}

#[test]
fn a_text_and_a_file_beside_a_text_are_answered() {
    with_the_clipboard("reads", |stage| {
        put_a_text("echo one\r\necho two");
        order_to_read(stage, 1);
        let lines = Clipboard::Text("echo one\r\necho two".to_owned());
        assert_eq!(answer_to(stage, 1), lines);

        put_a_file_and_a_text();
        order_to_read(stage, 2);
        let file = Clipboard::Files(vec![FILE.to_owned()]);
        assert_eq!(answer_to(stage, 2), file);
    });
}

#[test]
fn a_text_that_is_too_long_and_a_picture_are_answered_apart() {
    with_the_clipboard("reads-no-text", |stage| {
        put_a_text(&"a".repeat(1_000_001));
        order_to_read(stage, 1);
        assert_eq!(answer_to(stage, 1), Clipboard::MoreThanAskedFor);

        put_a_text(&"한".repeat(400_000));
        order_to_read(stage, 2);
        assert_eq!(answer_to(stage, 2), Clipboard::MoreThanAskedFor);

        put_a_picture_of_one_pixel();
        order_to_read(stage, 3);
        assert_eq!(answer_to(stage, 3), Clipboard::NeitherTextNorFiles);
    });
}

#[test]
fn a_clipboard_that_is_held_for_a_moment_is_read_and_written_after_it() {
    with_the_clipboard("held-for-a-moment", |stage| {
        put_a_text("echo pasted");
        held_for_a_moment_after(|| order_to_read(stage, 1));
        let pasted = Clipboard::Text("echo pasted".to_owned());
        assert_eq!(answer_to(stage, 1), pasted);

        held_for_a_moment_after(|| order_to_write(stage, (2, "copied")));
        assert!(is_written(stage, 2));
        assert_eq!(text_now().as_deref(), Some("copied"));
    });
}

#[test]
fn a_clipboard_that_stays_held_is_given_up_while_the_window_goes_on() {
    with_the_clipboard("stays-held", |stage| {
        put_a_text("echo pasted");
        let clipboard = held_open();
        let start = Instant::now();
        order_to_write(stage, (1, "copied"));
        order_to_read(stage, 2);
        let fonts = Order::UseFonts(FontOrder {
            number: 3,
            size: 14.0,
            families: Vec::new(),
        });
        send(stage, &fonts);

        assert!(!is_written(stage, 1));
        assert_eq!(answer_to(stage, 2), Clipboard::NeitherTextNorFiles);
        assert!(start.elapsed() < LONGER_THAN_THE_TRIES);
        thread::sleep(LONGER_THAN_THE_TRIES.saturating_sub(start.elapsed()));
        drop(clipboard);

        let told = stage.told();
        let place_of = |is_it: fn(&Told) -> bool| told.iter().position(is_it).unwrap();
        let of_the_measures = place_of(|told| matches!(told, Told::Metrics(_)));
        let of_the_answer = place_of(|told| matches!(told, Told::ClipboardWritten(_)));
        assert!(of_the_measures < of_the_answer);

        assert_eq!(text_now().as_deref(), Some("echo pasted"));
        order_to_write(stage, (4, "copied after it"));
        assert!(is_written(stage, 4));
    });
}
