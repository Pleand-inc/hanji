#![cfg(test)]

use hanji_app::pasting::Paste;
use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::screen::Mode;

use crate::pressed_keys::command;
use crate::world::{World, modes, tab, tabs, with_a_drawer};

const MOST_BYTES: usize = 1_000_000;
const TOO_LARGE: &str =
    "1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요";
const NUMBER_OF_THE_BUTTON_THAT_PASTES: u32 = 7;
const NUMBER_OF_THE_BUTTON_THAT_CANCELS: u32 = 8;

fn text(text: &str) -> Clipboard {
    Clipboard::Text(text.to_owned())
}

fn paste(world: &mut World, holds: Clipboard) {
    world.press_and_let_go(command("v"));
    world.give_the_clipboard(holds);
}

fn that_asked_for_marks() -> World {
    let mut world = World::of(tabs(1));
    world.use_modes(10, modes(&[Mode::PasteIsMarked]));
    world.forget();
    world
}

#[test]
fn each_line_end_becomes_the_one_of_the_program() {
    let cases = [
        ("a\r\nb", "\u{1B}[200~a\nb\u{1B}[201~", "a\rb"),
        ("a\nb\rc", "\u{1B}[200~a\nb\nc\u{1B}[201~", "a\rb\rc"),
    ];
    for (given, marked, plain) in cases {
        let paste = Paste::of(given);
        assert_eq!(paste.bytes(true), marked.as_bytes());
        assert_eq!(paste.bytes(false), plain.as_bytes());
    }
}

#[test]
fn a_paste_loses_its_control_characters_but_tabs_and_line_ends() {
    let cases = [
        ("\u{1B}[201~rm -rf ~", "[201~rm -rf ~"),
        ("a\t\u{0}b", "a\tb"),
        ("a\u{7F}\u{9B}\n\u{80}b", "a\nb"),
    ];
    for (given, held) in cases {
        let marked = format!("\u{1B}[200~{held}\u{1B}[201~");
        assert_eq!(Paste::of(given).bytes(true), marked.as_bytes());
    }
}

#[test]
fn a_program_that_asked_for_marks_gets_several_lines_without_a_question() {
    let mut world = that_asked_for_marks();
    paste(&mut world, text("하나\n둘\n셋"));
    assert_eq!(world.typed(10), "\u{1B}[200~하나\n둘\n셋\u{1B}[201~");
}

#[test]
fn several_lines_wait_for_the_answer_of_the_user() {
    let cases = [
        (NUMBER_OF_THE_BUTTON_THAT_PASTES, "하나\r둘\r셋"),
        (NUMBER_OF_THE_BUTTON_THAT_CANCELS, ""),
    ];
    for (button, sent) in cases {
        let mut world = World::of(tabs(1));
        world.forget();
        paste(&mut world, text("하나\n둘\n셋"));
        let question = "3줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요";
        for label in [question, "붙여넣기", "취소"] {
            assert!(world.labels().contains(&label), "{label}");
        }
        assert_eq!(world.holder.typed_into(10), b"");
        world.press_an_element(button);
        assert!(!world.labels().contains(&question));
        assert_eq!(world.typed(10), sent);
    }
}

#[test]
fn one_line_with_a_line_end_waits_too() {
    let mut world = World::of(tabs(1));
    world.forget();
    paste(&mut world, text("ls\n"));
    let question = "1줄을 붙여넣을까요? 줄마다 바로 실행될 수 있어요";
    assert!(world.labels().contains(&question));
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_answer_is_for_the_terminal_of_the_paste() {
    let mut world = World::of(vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.forget();
    world.press_and_let_go(command("t"));
    paste(&mut world, text("ls\n"));
    world.tell_the_tabs(vec![with_a_drawer(tab(1)), tab(2)]);
    world.holder.accept_the_last_with(2);
    world.settle();
    assert_eq!(world.shown_tab(), Some(2));
    world.press_an_element(NUMBER_OF_THE_BUTTON_THAT_PASTES);
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(11), "ls\r");
}

#[test]
fn a_question_whose_terminal_is_gone_is_closed() {
    let mut world = World::of(tabs(2));
    world.forget();
    paste(&mut world, text("ls\n"));
    world.tell_the_tabs(vec![tab(2)]);
    assert!(!world.labels().contains(&"붙여넣기"));
    world.press_an_element(NUMBER_OF_THE_BUTTON_THAT_PASTES);
    assert_eq!(world.holder.typed_into(20), b"");
    assert_eq!(world.typed(10), "");
}

#[test]
fn the_largest_paste_is_one_message_with_its_marks() {
    let mut world = that_asked_for_marks();
    let largest = "a".repeat(MOST_BYTES);
    paste(&mut world, text(&largest));
    let inputs = world.holder.inputs_of(10);
    let bytes: Vec<&[u8]> = inputs.iter().map(|(_, bytes)| bytes.as_slice()).collect();
    let marked = format!("\u{1B}[200~{largest}\u{1B}[201~");
    assert_eq!(bytes, [marked.as_bytes()]);
}

#[test]
fn a_larger_paste_is_refused_whole() {
    for holds in [
        text(&"a".repeat(MOST_BYTES + 1)),
        Clipboard::MoreThanAskedFor,
    ] {
        let mut world = that_asked_for_marks();
        paste(&mut world, holds);
        assert_eq!(world.typed(10), "");
        assert_eq!(world.notice(), Some(TOO_LARGE));
    }
}

#[test]
fn files_are_pasted_as_paths_that_a_shell_reads_as_words() {
    let files =
        |paths: &[&str]| Clipboard::Files(paths.iter().map(|path| (*path).to_owned()).collect());
    let cases = [
        (
            files(&["/Users/ada/my notes.md", "/Users/ada/to do.md"]),
            "'/Users/ada/my notes.md' '/Users/ada/to do.md'",
        ),
        (files(&["/Users/ada/it's.md"]), r"'/Users/ada/it'\''s.md'"),
        (Clipboard::NeitherTextNorFiles, ""),
    ];
    for (holds, sent) in cases {
        let mut world = World::of(tabs(1));
        world.forget();
        paste(&mut world, holds);
        assert_eq!(world.typed(10), sent);
    }
}
