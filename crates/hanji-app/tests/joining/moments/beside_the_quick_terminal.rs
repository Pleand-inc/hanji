#![cfg(test)]

use super::added::{NOTES, NOTES_WHAT_IS_DONE, is_done, noted, that_notes_what_is_done};
use crate::quick_terminal::opened::{SHELL, shown_with};
use crate::world::tabs;

#[test]
fn a_tab_that_is_done_runs_its_function_in_the_main_window_alone() {
    let mut of_the_main_window = that_notes_what_is_done(2);
    is_done(&mut of_the_main_window, 2);
    assert_eq!(noted(&of_the_main_window), ["done 2"]);

    let mut beside_it = shown_with(&format!("{NOTES}\n{NOTES_WHAT_IS_DONE}"));
    beside_it.tell_the_tabs(tabs(2));
    is_done(&mut beside_it, 2);
    beside_it.wait(10_000);
    assert_eq!(noted(&beside_it), [""; 0]);
    beside_it.type_text("l");
    assert_eq!(beside_it.typed(SHELL), "l");
}
