#![cfg(test)]

use hanji_configuration::pipe::told::Clipboard;
use hanji_protocol::screen::Mode;
use hanji_protocol::versions::Versions;

use crate::elsewhere::world_with_others::{AT_WORK, WorldWithOthers};
use crate::finding::searched::{find, word};
use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::{ESCAPE, command, named};
use crate::world::{World, modes, tab, tabs, with_a_drawer};

const A_FILE_ON_A_DRIVE: &str = r"C:\work\b.txt";
const A_FILE_AS_THIS_SYSTEM_WRITES_IT: &str = r"'C:\work\b.txt'";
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

fn files(paths: &[&str]) -> Clipboard {
    Clipboard::Files(paths.iter().map(|path| (*path).to_owned()).collect())
}

fn holder_with_a_tab_in_dev() -> HolderOfATest {
    let mut holder = HolderOfATest::with(tabs(1));
    holder.runs_in_the_distribution(10, "dev");
    holder
}

fn with_a_tab_in_dev() -> World {
    let mut world = World::with(holder_with_a_tab_in_dev(), "");
    world.forget();
    world
}

#[test]
fn files_reach_a_program_in_a_distribution_as_it_opens_them() {
    let cases: [(&[&str], &str); 4] = [
        (
            &[r"C:\work\a file.txt", r"D:\it's\한글.txt", r"C:\work\b.txt"],
            r"'/mnt/c/work/a file.txt' '/mnt/d/it'\''s/한글.txt' '/mnt/c/work/b.txt'",
        ),
        (
            &[
                r"\\wsl.localhost\dev\home\person\a.png",
                r"\\wsl$\dev\etc\hosts",
                r"\\WSL.LOCALHOST\Dev\home\person\B.png",
                r"\\WSL$\DEV\etc\fstab",
            ],
            "'/home/person/a.png' '/etc/hosts' '/home/person/B.png' '/etc/fstab'",
        ),
        (&[r"\\wsl.localhost\dev\"], "'/'"),
        (
            &[
                r"\\server\share\it's.txt",
                r"\\wsl.localhost\play\etc\hosts",
                r"C:\work\b.txt",
            ],
            r"'\\server\share\it'\''s.txt' '\\wsl.localhost\play\etc\hosts' '/mnt/c/work/b.txt'",
        ),
    ];
    for (paths, sent) in cases {
        let mut world = with_a_tab_in_dev();
        paste(&mut world, files(paths));
        assert_eq!(world.typed(10), sent);
        assert_eq!(world.notice(), None);
    }
}

#[test]
fn a_text_that_reads_as_a_path_reaches_a_program_in_a_distribution_as_it_is() {
    let mut world = with_a_tab_in_dev();
    paste(&mut world, text(r"C:\work\a.png"));
    assert_eq!(world.typed(10), r"C:\work\a.png");
}

#[test]
fn two_lines_that_read_as_paths_keep_their_letters_between_the_marks() {
    let mut world = with_a_tab_in_dev();
    world.use_modes(10, modes(&[Mode::PasteIsMarked]));
    world.forget();
    let lines = "C:\\work\\a.png\nC:\\work\\b.png";
    paste(&mut world, text(lines));
    assert_eq!(world.typed(10), format!("\u{1B}[200~{lines}\u{1B}[201~"));
}

#[test]
fn a_file_is_pasted_as_this_system_writes_it_when_the_holder_names_no_distribution() {
    let mut holder = holder_with_a_tab_in_dev();
    holder.spoken = Versions {
        lowest: 2,
        highest: 5,
    };
    let mut world = World::with(holder, "");
    world.forget();
    paste(&mut world, files(&[A_FILE_ON_A_DRIVE]));
    assert_eq!(world.typed(10), A_FILE_AS_THIS_SYSTEM_WRITES_IT);
}

#[test]
fn a_file_is_pasted_as_this_system_writes_it_once_the_terminal_has_no_distribution() {
    let mut world = with_a_tab_in_dev();
    world.holder.runs_in_no_distribution(10);
    world.settle();
    paste(&mut world, files(&[A_FILE_ON_A_DRIVE]));
    assert_eq!(world.typed(10), A_FILE_AS_THIS_SYSTEM_WRITES_IT);
}

fn text_of_the_field_after_a_paste(world: &mut World) -> String {
    paste(world, files(&[A_FILE_ON_A_DRIVE]));
    word(world)
}

#[test]
fn a_field_over_a_terminal_in_a_distribution_gets_a_file_as_this_system_writes_it() {
    let mut world = with_a_tab_in_dev();
    world.press_and_let_go(command("r"));
    let in_the_name = text_of_the_field_after_a_paste(&mut world);
    world.press_and_let_go(named(ESCAPE));
    find(&mut world, "");
    let in_the_find_bar = text_of_the_field_after_a_paste(&mut world);

    let mut others = WorldWithOthers::beside(holder_with_a_tab_in_dev(), &[AT_WORK]);
    others.open_the_list();
    others.press("조직 만들기");
    let in_the_panel = text_of_the_field_after_a_paste(&mut others.world);

    assert_eq!(
        [in_the_name, in_the_find_bar, in_the_panel],
        [A_FILE_AS_THIS_SYSTEM_WRITES_IT; 3]
    );
}

#[test]
fn files_are_pasted_as_paths_that_a_shell_reads_as_words() {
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
