#![cfg(test)]

use std::num::NonZeroU16;

use hanji_configuration::pipe::told::KeyPhase;
use hanji_window::happening::{Happening, Message};
use hanji_window::places_of_the_keys::Place;

const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_SYSCHAR: u32 = 0x0106;
const WM_SYSCOMMAND: u32 = 0x0112;
const WM_UNINITMENUPOPUP: u32 = 0x0125;
const WM_ENTERMENULOOP: u32 = 0x0211;
const WM_EXITMENULOOP: u32 = 0x0212;
const VK_B: u16 = 0x42;
const SCAN_CODE_OF_B: u8 = 0x30;
const WAS_DOWN: u32 = 0x4000_0000;
const COMES_UP: u32 = 0xC000_0000;

fn message(number: u32, first: usize, bits: u32) -> Message {
    let second = i64::from(bits.cast_signed());
    Message {
        number,
        first,
        second: isize::try_from(second).unwrap(),
    }
}

fn message_of_b(number: u32, bits: u32) -> Message {
    let place = u32::from(SCAN_CODE_OF_B) << 16;
    message(number, VK_B.into(), bits | place | 1)
}

fn phase_of_b(message: Message) -> KeyPhase {
    let Some(Happening::Key(key)) = message.happening() else {
        panic!("a key was awaited of {message:?}");
    };
    assert_eq!(
        (key.virtual_key, key.place),
        (VK_B, Place::of(SCAN_CODE_OF_B, false))
    );
    key.phase
}

#[test]
fn a_key_goes_down_is_held_and_comes_up_with_and_without_alt() {
    for (down, up) in [(WM_KEYDOWN, WM_KEYUP), (WM_SYSKEYDOWN, WM_SYSKEYUP)] {
        let messages = [(down, 0), (down, WAS_DOWN), (up, COMES_UP)];
        assert_eq!(
            messages.map(|(number, bits)| phase_of_b(message_of_b(number, bits))),
            [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Release]
        );
    }
}

#[test]
fn the_low_half_of_the_bits_says_how_many_times_a_key_went_down() {
    let times: Vec<u16> = [0x0030_0001, 0x4030_0003, 0x4030_0102]
        .into_iter()
        .filter_map(
            |bits| match message(WM_KEYDOWN, VK_B.into(), bits).happening() {
                Some(Happening::Key(key)) => Some(key.times),
                Some(_) | None => None,
            },
        )
        .collect();
    assert_eq!(times, [1, 3, 0x0102]);
}

#[test]
fn the_arrows_are_told_from_the_keypad_by_the_bit_of_an_extended_key() {
    let places: Vec<Option<u16>> = [0x014B_0001, 0x004B_0001]
        .into_iter()
        .map(|bits| match message(WM_KEYDOWN, 0x25, bits).happening() {
            Some(Happening::Key(key)) => key.place.number(),
            Some(_) | None => None,
        })
        .collect();
    assert_eq!(places, [Some(0x7B), Some(0x56)]);
}

#[test]
fn a_key_that_the_input_method_took_is_no_key() {
    for virtual_key in [0xE5, 0xE7] {
        assert_eq!(
            message(WM_KEYDOWN, virtual_key, 1).happening(),
            Some(Happening::KeyOfTheInputMethod)
        );
    }
}

#[test]
fn a_character_comes_with_and_without_alt_and_a_dead_one_apart() {
    for number in [0x0102, WM_SYSCHAR] {
        assert_eq!(
            message(number, 0xD55C, 1).happening(),
            Some(Happening::Character(0xD55C))
        );
    }
    for number in [0x0103, 0x0107] {
        assert_eq!(
            message(number, 0x5E, 1).happening(),
            Some(Happening::DeadCharacter)
        );
    }
}

#[test]
fn a_window_is_sized_and_minimised() {
    for way in [0, 2] {
        assert_eq!(
            message(0x0005, way, 0x0320_04B0).happening(),
            Some(Happening::Sized {
                width: 1200,
                height: 800
            })
        );
    }
    assert_eq!(
        message(0x0005, 1, 0).happening(),
        Some(Happening::Minimised)
    );
}

#[test]
fn another_scale_comes_with_its_dots_of_an_inch() {
    let dots_of_an_inch = NonZeroU16::new(144).unwrap();
    assert_eq!(
        message(0x02E0, 0x0090_0090, 0).happening(),
        Some(Happening::TheScaleChanged { dots_of_an_inch })
    );
    assert_eq!(message(0x02E0, 0, 0).happening(), None);
}

#[test]
fn the_other_messages_that_the_window_acts_on_are_told_apart() {
    let happenings = [
        (0x0007, Happening::Focused),
        (0x0008, Happening::Unfocused),
        (0x000F, Happening::Paint),
        (0x001A, Happening::TheSettingsChanged),
        (0x0113, Happening::Tick),
        (0x0231, Happening::BeganToMove),
        (0x0232, Happening::EndedToMove),
    ];
    for (number, happening) in happenings {
        assert_eq!(message(number, 0, 0).happening(), Some(happening));
    }
    let closing = 0x0010;
    assert_eq!(message(closing, 0, 0).happening(), None);
}

#[test]
fn the_message_that_windows_registered_for_a_made_button_is_told_apart_from_the_others() {
    let of_a_made_button = 0xC0A1;
    assert_eq!(
        message(of_a_made_button, 0, 0).happening_beside_a_made_button(of_a_made_button),
        Some(Happening::TheButtonWasMade)
    );
    assert_eq!(
        message(0xC0A2, 0, 0).happening_beside_a_made_button(of_a_made_button),
        None
    );
    assert_eq!(
        message(0x0113, 0, 0).happening_beside_a_made_button(of_a_made_button),
        Some(Happening::Tick)
    );
}

#[test]
fn a_menu_opens_and_ends_and_an_item_of_the_app_is_told_apart_from_those_of_windows() {
    assert_eq!(
        message(WM_ENTERMENULOOP, 0, 0).happening(),
        Some(Happening::AMenuOpened)
    );
    assert_eq!(
        message(WM_EXITMENULOOP, 0, 0).happening(),
        Some(Happening::AMenuEnded)
    );
    assert_eq!(
        message(WM_SYSCOMMAND, 0x30, 0).happening(),
        Some(Happening::ChosenInTheMenus(3))
    );
    assert_eq!(message(WM_SYSCOMMAND, 0xF020, 0).happening(), None);
}

#[test]
fn the_menu_of_the_window_closes_apart_from_the_menus_inside_it() {
    assert_eq!(
        message(WM_UNINITMENUPOPUP, 1, 0x2000_0000).happening(),
        Some(Happening::TheMenuOfTheWindowClosed)
    );
    assert_eq!(message(WM_UNINITMENUPOPUP, 1, 0).happening(), None);
}

#[test]
fn alt_opens_no_menu_of_windows_but_space_and_f4_reach_windows() {
    for number in [WM_SYSKEYDOWN, WM_SYSKEYUP, WM_SYSCHAR, 0x0107] {
        assert!(message(number, VK_B.into(), 1).is_kept_from_the_menu_of_windows());
    }
    assert!(!message_of_b(WM_KEYDOWN, 0).is_kept_from_the_menu_of_windows());
    let of_windows = [
        (WM_SYSKEYDOWN, 0x20),
        (WM_SYSKEYUP, 0x20),
        (WM_SYSCHAR, 0x20),
        (WM_SYSKEYDOWN, 0x73),
        (WM_SYSKEYUP, 0x73),
    ];
    for (number, first) in of_windows {
        let message = message(number, first, 1);
        assert!(!message.is_kept_from_the_menu_of_windows());
        assert_eq!(message.happening(), None);
    }
}
