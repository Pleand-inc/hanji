#![cfg(test)]

use hanji_configuration::pipe::told::{Clipboard, Modifier};

use crate::stage::Stage;
use crate::window::{ENTER, Window};

const V: (u16, &str) = (0x09, "v");
const FIRST_LINE_OF_THE_QUESTION: &str = "2줄을 붙여넣을까요?";
const TOO_LARGE: &str =
    "1MB보다 큰 글은 붙여넣을 수 없어요. 파일로 저장해서 경로를 붙여넣어 주세요";

fn that_asked_for_the_clipboard(stage: &Stage) -> Window {
    let mut window = stage.opens_a_window();
    window.until_it_shows_a_prompt();
    window.strikes(V, &[Modifier::Command]);
    window.until_it_is_asked_for_the_clipboard();
    window
}

#[test]
fn a_text_comes_before_what_was_typed_until_the_window_answered() {
    let stage = Stage::named("pasted-text");
    let mut window = that_asked_for_the_clipboard(&stage);

    window.types("a");
    window.answers_that_the_clipboard_holds(&Clipboard::Text("echo pasted-".to_owned()));

    window.until_the_prompt_holds("echo pasted-a");
}

#[test]
fn several_lines_run_after_the_question_is_answered() {
    let stage = Stage::named("pasted-lines");
    let mut window = that_asked_for_the_clipboard(&stage);

    let lines = "echo one\r\necho two\r\n".to_owned();
    window.answers_that_the_clipboard_holds(&Clipboard::Text(lines));
    window.until_it_shows_the_label(FIRST_LINE_OF_THE_QUESTION);
    window.strikes(ENTER, &[Modifier::Command]);

    window.until_it_shows_the_line("one");
    window.until_it_shows_the_line("two");
}

fn the_prompt_holds_after_a_paste(stage: &Stage, (files, held): ([&str; 2], &str)) {
    let mut window = that_asked_for_the_clipboard(stage);
    let files = files.map(str::to_owned).to_vec();
    window.answers_that_the_clipboard_holds(&Clipboard::Files(files));
    window.until_the_prompt_holds(held);
}

#[test]
fn files_are_pasted_as_windows_writes_their_paths() {
    let cases = [
        (
            [r"C:\work\a file.txt", r"C:\work\b.txt"],
            r#""C:\work\a file.txt" C:\work\b.txt"#,
        ),
        (
            [r"C:\work\a&b.txt", r"C:\work\한글.txt"],
            r#""C:\work\a&b.txt" C:\work\한글.txt"#,
        ),
        (
            [r"C:\work-1\a_2.txt", "C:/work/b.txt"],
            r"C:\work-1\a_2.txt C:/work/b.txt",
        ),
    ];
    for (number, case) in cases.into_iter().enumerate() {
        let stage = Stage::named(&format!("pasted-files-{number}"));
        the_prompt_holds_after_a_paste(&stage, case);
    }
}

#[test]
fn files_are_pasted_into_a_program_in_a_distribution_as_it_opens_them() {
    let mut stage = Stage::named("pasted-in-wsl");
    stage.runs_cmd_in_place_of_wsl("-d dev");
    let files = [r"C:\work\a file.txt", r"\\wsl.localhost\dev\etc\hosts"];
    let held = "'/mnt/c/work/a file.txt' '/etc/hosts'";
    the_prompt_holds_after_a_paste(&stage, (files, held));
}

#[test]
fn more_than_a_paste_holds_is_told_and_only_what_was_typed_reaches_the_program() {
    let stage = Stage::named("pasted-too-much");
    let mut window = that_asked_for_the_clipboard(&stage);

    window.types("a");
    window.answers_that_the_clipboard_holds(&Clipboard::MoreThanAskedFor);

    window.until_it_shows_the_label(TOO_LARGE);
    window.until_the_prompt_holds("a");
}

#[test]
fn a_clipboard_of_neither_text_nor_files_gives_way_to_what_was_typed() {
    let stage = Stage::named("pasted-nothing");
    let mut window = that_asked_for_the_clipboard(&stage);

    window.types("a");
    window.answers_that_the_clipboard_holds(&Clipboard::NeitherTextNorFiles);

    window.until_the_prompt_holds("a");
}
