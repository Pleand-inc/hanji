#![cfg(test)]

use hanji_window::windows::taskbar::{
    icon_of, number_of_the_message_of_a_made_button, set_the_disc,
};
use winsafe::HWND;
use winsafe::prelude::Handle;

const FIRST_NUMBER_THAT_WINDOWS_REGISTERS: u32 = 0xC000;

#[test]
fn windows_reads_an_icon_from_the_file_of_a_disc() {
    for count in [3, 12] {
        assert!(icon_of(count).is_ok(), "the disc of {count}");
    }
}

#[test]
fn a_window_that_does_not_exist_gets_no_disc() {
    assert!(set_the_disc(&HWND::NULL, 2).is_err());
}

#[test]
fn windows_registers_the_message_of_a_made_button() {
    let number = number_of_the_message_of_a_made_button().unwrap();
    assert!(number >= FIRST_NUMBER_THAT_WINDOWS_REGISTERS);
    assert_eq!(number_of_the_message_of_a_made_button(), Some(number));
}
