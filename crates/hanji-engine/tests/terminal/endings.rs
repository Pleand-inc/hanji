#![cfg(test)]

use hanji_engine::terminal::{
    CursorLook, InputModes, KeyForm, ModifyOtherKeys, MouseForm, MouseReports, ScreenInUse,
    Terminal,
};

use crate::history::{history_of, numbered_lines};
use crate::reading::{after, cursor_of, numbers, row_of, rows_in, rows_of};

const COMMAND_BEGINS: &str = "\x1B]133;C\x1B\\";
const COMMAND_ENDS: &str = "\x1B]133;D\x1B\\";
const PROMPT: &str = "\x1B]133;A\x1B\\";
const MODES_OF_AN_AGENT: &str = "\x1B[>1u\x1B[>4;2m\x1B[?1003;1006;1004;2004;1;66h\x1B[?1007l";

fn holds_a_picture(terminal: &mut Terminal) -> bool {
    terminal.take(b"\x1B[?2026$p");
    terminal.take_the_replies() == b"\x1B[?2026;1$y"
}

fn modes_of_an_agent() -> InputModes {
    InputModes {
        cursor_keys: KeyForm::Application,
        keypad: KeyForm::Application,
        mouse: MouseReports::AllMotion,
        mouse_form: MouseForm::Sgr,
        wheel_sends_cursor_keys: false,
        focus_is_reported: true,
        paste_is_marked: true,
        modify_other_keys: ModifyOtherKeys::Level2,
    }
}

fn a_hundred_rows() -> String {
    "row\r\n".repeat(100)
}

#[test]
fn the_modes_of_a_killed_command_end_at_the_next_mark() {
    for mark in [COMMAND_ENDS, PROMPT] {
        let command = format!("{COMMAND_BEGINS}{MODES_OF_AN_AGENT}\x1B[?25l");
        let mut terminal = after((80, 24), &command);
        assert_eq!(terminal.input_modes(), modes_of_an_agent());
        terminal.take(mark.as_bytes());
        assert_eq!(terminal.input_modes(), InputModes::default(), "{mark:?}");
        assert_eq!(terminal.cursor_look(), CursorLook::default(), "{mark:?}");
        assert_eq!(terminal.keyboard_flags(), 0, "{mark:?}");
    }
}

#[test]
fn a_shell_gets_the_modes_and_the_flags_back_that_it_had_before_the_command() {
    let shell = "\x1B[>5u\x1B[?2004h\x1B[?25l";
    let command = "\x1B[>1u\x1B[=3u\x1B[?2004l\x1B[?1000h\x1B[?25h";
    let text = format!("{shell}{COMMAND_BEGINS}{command}{COMMAND_ENDS}");
    let terminal = after((80, 24), &text);
    assert_eq!(terminal.keyboard_flags(), 5);
    assert_eq!(
        terminal.input_modes(),
        InputModes {
            paste_is_marked: true,
            ..InputModes::default()
        }
    );
    assert!(!terminal.cursor_look().is_shown);
}

#[test]
fn without_marks_the_modes_of_a_command_stay() {
    let terminal = after((80, 24), "\x1B[>1u$");
    assert_eq!(terminal.keyboard_flags(), 1);
}

#[test]
fn a_mark_without_a_command_before_it_changes_no_mode() {
    for mark in [COMMAND_ENDS, PROMPT] {
        let terminal = after((80, 24), &format!("\x1B[>1u{mark}"));
        assert_eq!(terminal.keyboard_flags(), 1, "{mark:?}");
    }
}

#[test]
fn a_full_screen_command_that_was_killed_in_a_picture_leaves_the_main_screen() {
    let command = "\x1B[?1049h\x1B[>15u\x1B[?25l\x1B[?2026h";
    let text = format!("before{COMMAND_BEGINS}{command}{COMMAND_ENDS}{PROMPT}$");
    let mut terminal = after((80, 24), &text);
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(row_of(&terminal, 1), "before");
    assert_eq!(row_of(&terminal, 2), "$");
    assert!(terminal.cursor_look().is_shown);
    assert_eq!(terminal.keyboard_flags(), 0);
    assert!(!holds_a_picture(&mut terminal));
}

#[test]
fn the_alternate_screen_of_a_command_is_left_as_its_sequence_leaves_it() {
    for (mode, cursor) in [("1049", (3, 4)), ("1047", (9, 9)), ("47", (9, 9))] {
        let command = format!("{COMMAND_BEGINS}\x1B[?{mode}h\x1B[9;9H{COMMAND_ENDS}");
        let terminal = after((80, 24), &format!("\x1B[3;4H{command}"));
        assert_eq!(terminal.screen_in_use(), ScreenInUse::Main, "{mode}");
        assert_eq!(cursor_of(&terminal), cursor, "{mode}");
    }
}

#[test]
fn an_alternate_screen_that_was_entered_before_the_command_stays() {
    let text = format!("\x1B[?1049h{COMMAND_BEGINS}text{COMMAND_ENDS}");
    let terminal = after((80, 24), &text);
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Alternate);
    assert_eq!(row_of(&terminal, 1), "text");
}

#[test]
fn a_mode_that_the_shell_sets_after_the_end_of_a_command_stays() {
    let text = format!("{COMMAND_BEGINS}{COMMAND_ENDS}\x1B[>1u{PROMPT}");
    assert_eq!(after((80, 24), &text).keyboard_flags(), 1);
}

#[test]
fn a_full_reset_forgets_the_start_of_a_command() {
    let text = format!("\x1B[>5u{COMMAND_BEGINS}\x1Bc{COMMAND_ENDS}");
    assert_eq!(after((80, 24), &text).keyboard_flags(), 0);
}

#[test]
fn the_end_of_the_program_puts_the_modes_of_an_agent_back_and_leaves_its_text() {
    let on_both_screens = "\x1B[?47h\x1B[>1u\x1B[?47l";
    let lines = format!("{}\r\n", numbered_lines(60));
    let text = format!("{lines}{on_both_screens}{MODES_OF_AN_AGENT}bye");
    let mut terminal = after((80, 24), &text);
    assert_eq!(terminal.input_modes(), modes_of_an_agent());
    assert_eq!(terminal.keyboard_flags(), 1);
    terminal.the_program_ended();
    assert_eq!(terminal.input_modes(), InputModes::default());
    assert_eq!(terminal.keyboard_flags(), 0);
    assert_eq!(rows_in(&terminal, 1, 23), numbers(38, 60));
    assert_eq!(row_of(&terminal, 24), "bye");
    assert_eq!(history_of(&terminal), numbers(1, 37));
    assert_eq!(cursor_of(&terminal), (24, 4));
    terminal.take(b"\x1B[?47h");
    assert_eq!(terminal.keyboard_flags(), 0);
}

#[test]
fn the_end_of_a_full_screen_program_shows_the_main_screen_and_the_cursor() {
    let main = format!("{}\x1B[5;3H", numbered_lines(60));
    let program = format!("\x1B[?1049h\x1B[?25l{}", a_hundred_rows());
    let mut terminal = after((80, 24), &format!("{main}{program}"));
    terminal.the_program_ended();
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(rows_of(&terminal), numbers(37, 60));
    assert_eq!(history_of(&terminal), numbers(1, 36));
    assert_eq!(cursor_of(&terminal), (5, 3));
    assert!(terminal.cursor_look().is_shown);
    assert!(!terminal.last_row_of_the_history_goes_on());
}

#[test]
fn the_end_of_the_program_leaves_an_alternate_screen_without_a_saved_cursor_in_its_place() {
    let mut terminal = after((80, 24), "\x1B[3;4H\x1B[?47h\x1B[9;9H");
    terminal.the_program_ended();
    assert_eq!(terminal.screen_in_use(), ScreenInUse::Main);
    assert_eq!(cursor_of(&terminal), (9, 9));
}

#[test]
fn the_end_of_the_program_on_the_main_screen_restores_no_cursor() {
    let mut terminal = after((80, 24), "\x1B[?1049h\x1B[?1049l\x1B[7;7H");
    terminal.the_program_ended();
    assert_eq!(cursor_of(&terminal), (7, 7));
}

#[test]
fn the_end_of_the_program_ends_a_held_picture() {
    let mut terminal = after((80, 24), "\x1B[?2026herror");
    assert!(holds_a_picture(&mut terminal));
    terminal.the_program_ended();
    assert!(!holds_a_picture(&mut terminal));
    assert_eq!(row_of(&terminal, 1), "error");
}

#[test]
fn the_end_of_the_program_leaves_the_shape_of_the_cursor() {
    let mut terminal = after((80, 24), "\x1B[5 q");
    let look = terminal.cursor_look();
    terminal.the_program_ended();
    assert_eq!(terminal.cursor_look(), look);
}
