#![cfg(test)]

use std::thread;

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::told::KeysNotTaken;
use hanji_configuration::quick_terminal::QuickTerminalOptions;
use winsafe::prelude::Handle;
use winsafe::{HWND, LockSetForegroundWindow, SysResult, co};

use super::held_keys::{alone_with_the_key, answers, have_held};
use super::its_options::{alone_with_its_options, use_the_options};
use super::{
    A, ALT, B, BELOW_THE_QUICK_TERMINAL, CONTROL_AND_ALT, ENTER, NO_KEY,
    TIME_IN_WHICH_IT_WOULD_COME_OR_GO, Way, assert_back_in, assert_hidden,
    codes_of_the_pressed_keys, move_keys_while_held, press_the_key,
    quick_terminal_with_the_keyboard, show_by_the_key, shown_quick_terminal, strike,
};
use crate::front::come_to_the_front;
use crate::orders::send;
use crate::other_program::{Got, OtherProgram, VK_F5, VK_F12, VK_K};
use crate::stage::{Stage, wait_until};
use crate::windows_of_a_process::visible_windows_of;

const CONTROL: u16 = 0x1D;
const SHIFT: u16 = 0x2A;
const CONTROL_AND_SHIFT: [u16; 2] = [CONTROL, SHIFT];
const ALL_THREE: [u16; 3] = [CONTROL, SHIFT, ALT];
const K: u16 = 0x25;
const F5: u16 = 0x3F;
const F12: u16 = 0x58;
const NUMBER_OF_A_KEY_OF_THE_TEST: i32 = 1;

fn strike_with(held: &[u16], key: u16) {
    move_keys_while_held(held, &[(key, Way::Down), (key, Way::Up)]);
}

fn without_use(written: &[&str]) -> KeysNotTaken {
    KeysNotTaken {
        without_use: written.iter().map(|key| (*key).to_owned()).collect(),
        ..KeysNotTaken::default()
    }
}

fn of_another_program(written: &str) -> KeysNotTaken {
    KeysNotTaken {
        of_other_programs: vec![written.to_owned()],
        ..KeysNotTaken::default()
    }
}

fn assert_never_shown(stage: &Stage) {
    thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
    assert_eq!(shown_quick_terminal(stage), None);
}

pub struct KeyOfTheTest;

impl KeyOfTheTest {
    pub fn registered((modifiers, key): (co::MOD, co::VK)) -> SysResult<Self> {
        HWND::NULL.RegisterHotKey(NUMBER_OF_A_KEY_OF_THE_TEST, modifiers, key)?;
        Ok(Self)
    }
}

impl Drop for KeyOfTheTest {
    fn drop(&mut self) {
        HWND::NULL
            .UnregisterHotKey(NUMBER_OF_A_KEY_OF_THE_TEST)
            .unwrap_or_default();
    }
}

#[test]
fn each_form_shows_and_hides_it_and_the_program_in_front_gets_no_such_key() {
    alone_with_its_options("quick-forms", |stage| {
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        let forms = [
            ("cmd+k", &CONTROL_AND_SHIFT[..], K),
            ("cmd+shift+k", &ALL_THREE[..], K),
            ("ctrl+k", &[CONTROL][..], K),
            ("ctrl+opt+k", &CONTROL_AND_ALT[..], K),
            ("opt+k", &[ALT][..], K),
            ("f5", &[][..], F5),
        ];
        for (written, held, key) in forms {
            assert_eq!(have_held(stage, &[written]), KeysNotTaken::default());
            strike_with(held, key);
            quick_terminal_with_the_keyboard(stage);
            strike_with(held, key);
            assert_hidden(stage);
            assert_back_in(&other);
        }
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Letter('a')]);
    });
}

#[test]
fn a_key_that_has_no_form_stays_with_the_program_in_front_and_is_told() {
    alone_with_its_options("quick-no-form", |stage| {
        let not_taken = have_held(stage, &["cmd+ctrl+k", "cmd+opt+k"]);
        let written = ["global:cmd+ctrl+k", "global:cmd+opt+k"];
        assert_eq!(not_taken, without_use(&written));

        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        for held in [&[CONTROL][..], &[ALT], &CONTROL_AND_SHIFT, &ALL_THREE] {
            strike_with(held, K);
        }
        strike(A);
        let four_times = [Got::Key(VK_K); 4];
        assert_eq!(
            other.got_until('a'),
            [&four_times[..], &[Got::Letter('a')]].concat()
        );
        assert_never_shown(stage);
    });
}

#[test]
fn f12_stays_with_the_program_in_front_and_is_told() {
    alone_with_its_options("quick-f12", |stage| {
        let not_taken = have_held(stage, &["f12", "ctrl+opt+f12"]);
        let written = ["global:f12", "global:ctrl+opt+f12"];
        assert_eq!(not_taken, without_use(&written));

        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        strike(F12);
        strike_with(&CONTROL_AND_ALT, F12);
        strike(A);
        let expected = [Got::Key(VK_F12), Got::Key(VK_F12), Got::Letter('a')];
        assert_eq!(other.got_until('a'), expected);
        assert_never_shown(stage);
    });
}

#[test]
fn while_no_key_is_named_the_program_in_front_gets_each() {
    alone_with_its_options("quick-no-key", |stage| {
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        press_the_key();
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Enter, Got::Letter('a')]);
        assert_never_shown(stage);
        assert_eq!(answers(stage), []);
    });
}

#[test]
fn a_key_that_is_named_no_longer_is_given_back_and_the_new_one_shows_it() {
    alone_with_the_key("quick-another-key", |stage| {
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        assert_eq!(have_held(stage, &["f5"]), KeysNotTaken::default());

        press_the_key();
        strike(A);
        assert_eq!(other.got_until('a'), [Got::Enter, Got::Letter('a')]);
        assert_eq!(shown_quick_terminal(stage), None);
        strike(F5);
        quick_terminal_with_the_keyboard(stage);
    });
}

#[test]
fn of_two_keys_one_shows_it_and_the_other_hides_it() {
    alone_with_its_options("quick-two-keys", |stage| {
        let not_taken = have_held(stage, &["f5", "ctrl+opt+enter"]);
        assert_eq!(not_taken, KeysNotTaken::default());
        strike(F5);
        quick_terminal_with_the_keyboard(stage);
        press_the_key();
        assert_hidden(stage);
    });
}

#[test]
fn it_stays_shown_when_its_key_is_taken_away() {
    alone_with_the_key("quick-key-away", |stage| {
        let shown = show_by_the_key(stage);
        assert_eq!(have_held(stage, &[]), KeysNotTaken::default());
        press_the_key();
        thread::sleep(TIME_IN_WHICH_IT_WOULD_COME_OR_GO);
        assert_eq!(shown_quick_terminal(stage), Some(shown));
    });
}

#[test]
fn a_key_that_another_program_holds_is_told_until_that_program_ended() {
    alone_with_its_options("quick-key-of-another", |stage| {
        let key_of_the_test = KeyOfTheTest::registered((co::MOD::default(), co::VK::F5)).unwrap();
        let not_taken = have_held(stage, &["f5", "ctrl+opt+enter"]);
        assert_eq!(not_taken, of_another_program("global:f5"));
        press_the_key();
        quick_terminal_with_the_keyboard(stage);
        press_the_key();
        assert_hidden(stage);

        drop(key_of_the_test);
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        come_to_the_front(stage);
        assert!(wait_until(|| {
            answers(stage).last() == Some(&KeysNotTaken::default())
        }));
        other.come_to_the_front();
        strike(F5);
        quick_terminal_with_the_keyboard(stage);
        press_the_key();
        assert_back_in(&other);
        strike(A);
        assert!(!other.got_until('a').contains(&Got::Key(VK_F5)));
    });
}

#[test]
fn a_second_hanji_is_told_that_another_program_holds_the_key_of_the_first() {
    alone_with_the_key("quick-first-hanji", |stage| {
        let second = Stage::open("quick-second-hanji");
        use_the_options(&second, QuickTerminalOptions::default());
        let not_taken = have_held(&second, &["ctrl+opt+enter"]);
        assert_eq!(not_taken, of_another_program("global:ctrl+opt+enter"));

        show_by_the_key(stage);
        assert_eq!(shown_quick_terminal(&second), None);
    });
}

#[test]
fn until_the_first_press_only_the_main_window_is_on_the_screen() {
    alone_with_the_key("quick-one-window", |stage| {
        assert_eq!(visible_windows_of(stage.hanji.id()).len(), 1);
        show_by_the_key(stage);
        assert_eq!(visible_windows_of(stage.hanji.id()).len(), 2);
    });
}

#[test]
fn the_command_shows_it_without_a_key_and_shows_and_hides_it_with_one() {
    alone_with_its_options("quick-by-the-command", |stage| {
        send(stage, &Order::Act(Act::ShowOrHideTheQuickTerminal));
        quick_terminal_with_the_keyboard(stage);
        assert_eq!(
            have_held(stage, &["ctrl+opt+enter"]),
            KeysNotTaken::default()
        );
        press_the_key();
        assert_hidden(stage);
    });
}

#[test]
fn while_windows_keeps_another_program_in_front_it_is_shown_without_the_keyboard() {
    alone_with_its_options("quick-locked-front", |stage| {
        assert_eq!(have_held(stage, &["cmd+enter"]), KeysNotTaken::default());
        let other = OtherProgram::in_front("before", BELOW_THE_QUICK_TERMINAL);
        let press = || strike_with(&CONTROL_AND_SHIFT, ENTER);

        LockSetForegroundWindow(co::LSFW::LOCK).unwrap();
        press();
        let is_shown = wait_until(|| shown_quick_terminal(stage).is_some());
        strike(A);
        let got_while_it_is_shown = other.got_until('a');
        press();
        let is_hidden = wait_until(|| shown_quick_terminal(stage).is_none());
        strike(B);
        let got_while_it_is_hidden = other.got_until('b');
        press();
        let is_shown_again = wait_until(|| shown_quick_terminal(stage).is_some());
        LockSetForegroundWindow(co::LSFW::UNLOCK).unwrap();

        assert_eq!([is_shown, is_hidden, is_shown_again], [true; 3]);
        assert_eq!(got_while_it_is_shown, [Got::Letter('a')]);
        assert_eq!(got_while_it_is_hidden, [Got::Letter('b')]);
        press();
        quick_terminal_with_the_keyboard(stage);
        assert_eq!(codes_of_the_pressed_keys(stage), NO_KEY);
    });
}
