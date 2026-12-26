#![cfg(test)]

use hanji_app::keys::table::{
    CODE_OF_BACKSPACE, CODE_OF_ENTER, CODE_OF_ESCAPE, Place, kitty_number_of_a_modifier,
    letter_of_the_us_layout, place_of,
};
use hanji_app::keys::{Forms, bytes_of, bytes_of_a_modifier, bytes_of_a_text};
use hanji_configuration::pipe::told::{KeyPhase, Modifier, ModifierKey};
use hanji_protocol::screen::{Mode, Modes};
use libghostty_vt::key;

use crate::comparison::{Compared, Comparison, KnownDifference};
use crate::strokes::{
    KEYS, KEYS_OF_THE_MODIFIERS, KeyOfBoth, PHASES, Stroke, every_set_of_modifiers,
    every_value_of_the_modes_of_a_key,
};

const LEVEL_THAT_TELLS_OTHER_KEYS: u8 = 2;
const FLAG_THAT_TELLS_REPEATS_AND_RELEASES: u8 = 2;
const FLAG_THAT_TELLS_OTHER_LETTERS: u8 = 4;
const FLAGS_THAT_TELL_A_TEXT_IN_A_SEQUENCE: u8 = 24;
const LAST_CODE_OF_A_KEY: u16 = 127;

const CODE_OF_TAB: u16 = 0x30;
const CODE_OF_F3: u16 = 0x63;
const CODE_OF_THE_SLASH: u16 = 44;
const CODE_OF_THE_BACKQUOTE: u16 = 50;

type StrokeInModes = (Stroke, Modes);

fn encoder_in(modes: Modes) -> key::Encoder<'static> {
    let mut encoder = key::Encoder::new().unwrap();
    encoder
        .set_cursor_key_application(modes.set.hold(Mode::CursorKeysInTheApplicationForm))
        .set_keypad_key_application(modes.set.hold(Mode::KeypadInTheApplicationForm))
        .set_ignore_keypad_with_numlock(false)
        .set_alt_esc_prefix(true)
        .set_modify_other_keys_state_2(
            modes.level_of_modify_other_keys == LEVEL_THAT_TELLS_OTHER_KEYS,
        )
        .set_kitty_flags(key::KittyKeyFlags::from_bits_retain(modes.keyboard_flags))
        .set_macos_option_as_alt(key::OptionAsAlt::True);
    encoder
}

fn encoders_of_every_value_of_the_modes() -> Vec<(Modes, key::Encoder<'static>)> {
    every_value_of_the_modes_of_a_key()
        .into_iter()
        .map(|modes| (modes, encoder_in(modes)))
        .collect()
}

fn encoded(encoder: &mut key::Encoder<'static>, event: &key::Event<'static>) -> Vec<u8> {
    let mut bytes = Vec::new();
    encoder.encode_to_vec(event, &mut bytes).unwrap();
    bytes
}

fn strokes_on(keys: &[KeyOfBoth]) -> Vec<Stroke> {
    let mut strokes = Vec::new();
    for key in keys {
        for held in every_set_of_modifiers() {
            strokes.extend(PHASES.map(|phase| Stroke {
                key: *key,
                phase,
                held,
            }));
        }
    }
    strokes
}

fn holds(compared: &Compared<StrokeInModes>, modifier: Modifier) -> bool {
    compared.input.0.held.hold(modifier)
}

fn holds_a_modifier(compared: &Compared<StrokeInModes>) -> bool {
    [Modifier::Shift, Modifier::Option, Modifier::Control]
        .into_iter()
        .any(|modifier| holds(compared, modifier))
}

fn has_a_kitty_flag(compared: &Compared<StrokeInModes>) -> bool {
    compared.input.1.keyboard_flags != 0
}

fn is_at_level_2(compared: &Compared<StrokeInModes>) -> bool {
    !has_a_kitty_flag(compared)
        && compared.input.1.level_of_modify_other_keys == LEVEL_THAT_TELLS_OTHER_KEYS
}

fn is_without_a_keyboard_mode(compared: &Compared<StrokeInModes>) -> bool {
    !has_a_kitty_flag(compared) && !is_at_level_2(compared)
}

fn place(compared: &Compared<StrokeInModes>) -> Option<Place> {
    place_of(compared.input.0.key.code)
}

fn has_one_of_the_codes(compared: &Compared<StrokeInModes>, codes: &[u16]) -> bool {
    codes.contains(&compared.input.0.key.code)
}

fn is_command(compared: &Compared<StrokeInModes>) -> bool {
    holds(compared, Modifier::Command)
}

fn is_a_sign_with_control_as_csi_u(compared: &Compared<StrokeInModes>) -> bool {
    is_without_a_keyboard_mode(compared)
        && place(compared).is_none()
        && holds(compared, Modifier::Control)
        && compared.reference.starts_with(b"\x1B[")
        && compared.reference.ends_with(b"u")
}

fn is_a_shifted_sign_with_another_control_byte(compared: &Compared<StrokeInModes>) -> bool {
    is_without_a_keyboard_mode(compared)
        && has_one_of_the_codes(compared, &[CODE_OF_THE_SLASH, CODE_OF_THE_BACKQUOTE])
        && holds(compared, Modifier::Control)
        && holds(compared, Modifier::Shift)
}

fn is_shift_alone_at_level_2(compared: &Compared<StrokeInModes>) -> bool {
    is_at_level_2(compared)
        && !holds(compared, Modifier::Option)
        && !holds(compared, Modifier::Control)
        && compared.reference.starts_with(b"\x1B[27;2;")
}

fn is_a_letter_with_caps_lock(compared: &Compared<StrokeInModes>) -> bool {
    let signs = compared.input.0.key.signs;
    !has_a_kitty_flag(compared)
        && signs.is_some_and(|(plain, _)| plain.is_ascii_alphabetic())
        && holds(compared, Modifier::CapsLock)
        && !holds(compared, Modifier::Shift)
        && (holds(compared, Modifier::Option) || holds(compared, Modifier::Control))
}

fn is_f3_with_a_modifier(compared: &Compared<StrokeInModes>) -> bool {
    !has_a_kitty_flag(compared)
        && has_one_of_the_codes(compared, &[CODE_OF_F3])
        && compared.reference.starts_with(b"\x1B[13;")
}

fn is_enter_tab_or_escape_with_a_modifier(compared: &Compared<StrokeInModes>) -> bool {
    is_without_a_keyboard_mode(compared)
        && has_one_of_the_codes(compared, &[CODE_OF_ENTER, CODE_OF_TAB, CODE_OF_ESCAPE])
        && compared.reference.starts_with(b"\x1B[27;")
}

fn is_backspace_with_control_at_level_2(compared: &Compared<StrokeInModes>) -> bool {
    is_at_level_2(compared)
        && has_one_of_the_codes(compared, &[CODE_OF_BACKSPACE])
        && compared.reference == b"\x08"
}

fn is_the_keypad_with_a_modifier(compared: &Compared<StrokeInModes>) -> bool {
    !has_a_kitty_flag(compared)
        && matches!(
            place(compared),
            Some(Place::Keypad { .. } | Place::KeypadEnter)
        )
        && holds_a_modifier(compared)
}

fn is_a_press_whose_phase_is_written_out(compared: &Compared<StrokeInModes>) -> bool {
    let (stroke, modes) = compared.input;
    modes.keyboard_flags & FLAG_THAT_TELLS_REPEATS_AND_RELEASES != 0
        && stroke.phase == KeyPhase::Press
        && matches!(place(compared), Some(Place::Letter(_)))
}

fn is_the_keypad_with_shift_and_other_letters(compared: &Compared<StrokeInModes>) -> bool {
    compared.input.1.keyboard_flags & FLAG_THAT_TELLS_OTHER_LETTERS != 0
        && matches!(place(compared), Some(Place::Keypad { .. }))
        && holds(compared, Modifier::Shift)
}

fn known_differences_of_a_key() -> Vec<KnownDifference<StrokeInModes>> {
    vec![
        KnownDifference {
            name: "Command is no modifier of a key for a program",
            covers: is_command,
        },
        KnownDifference {
            name: "Control with a sign gives a byte, and `CSI code ; modifiers u` in the reference",
            covers: is_a_sign_with_control_as_csi_u,
        },
        KnownDifference {
            name: "Control-Shift with / and with ` gives another byte",
            covers: is_a_shifted_sign_with_another_control_byte,
        },
        KnownDifference {
            name: "Shift alone keeps the form of its own at level 2",
            covers: is_shift_alone_at_level_2,
        },
        KnownDifference {
            name: "Caps Lock makes no capital with Option and with Control",
            covers: is_a_letter_with_caps_lock,
        },
        KnownDifference {
            name: "F3 with a modifier is `CSI 1 ; modifiers R`, and `CSI 13 ; modifiers ~` in the reference",
            covers: is_f3_with_a_modifier,
        },
        KnownDifference {
            name: "Enter, Tab and Escape are not told with their modifier before a program asks",
            covers: is_enter_tab_or_escape_with_a_modifier,
        },
        KnownDifference {
            name: "Control-Backspace is told with its modifier at level 2",
            covers: is_backspace_with_control_at_level_2,
        },
        KnownDifference {
            name: "The keypad with a modifier is typed as its sign in both of its modes",
            covers: is_the_keypad_with_a_modifier,
        },
        KnownDifference {
            name: "A press is not marked with `:1`",
            covers: is_a_press_whose_phase_is_written_out,
        },
        KnownDifference {
            name: "A key of the keypad has no shifted letter with flag 4",
            covers: is_the_keypad_with_shift_and_other_letters,
        },
    ]
}

#[test]
fn every_key_of_the_table_is_compared() {
    let is_compared = |keys: &[KeyOfBoth], code: u16| keys.iter().any(|key| key.code == code);
    for code in 0..=LAST_CODE_OF_A_KEY {
        if place_of(code).is_some() || letter_of_the_us_layout(code).is_some() {
            assert!(is_compared(&KEYS, code), "{code}");
        }
        if kitty_number_of_a_modifier(code).is_some() {
            assert!(is_compared(&KEYS_OF_THE_MODIFIERS, code), "{code}");
        }
    }
}

#[test]
fn a_key_has_the_form_of_the_reference() {
    let mut comparison = Comparison::with(known_differences_of_a_key());
    let mut encoders = encoders_of_every_value_of_the_modes();
    for stroke in strokes_on(&KEYS) {
        let key = stroke.of_the_app();
        let event = stroke.of_the_reference();
        for (modes, encoder) in &mut encoders {
            let forms = Forms {
                modes: *modes,
                option_is_alt: true,
            };
            comparison.take(&Compared {
                input: (stroke, *modes),
                app: bytes_of(&key, forms),
                reference: encoded(encoder, &event),
            });
        }
    }
    comparison.end();
}

#[test]
fn a_modifier_alone_has_the_form_of_the_reference() {
    let mut comparison = Comparison::with(vec![KnownDifference {
        name: "Command is no modifier of a key for a program",
        covers: is_command,
    }]);
    let mut encoders = encoders_of_every_value_of_the_modes();
    for stroke in strokes_on(&KEYS_OF_THE_MODIFIERS) {
        let key = ModifierKey {
            code: stroke.key.code,
            modifiers_after_it: stroke.held,
        };
        let event = stroke.of_the_reference();
        for (modes, encoder) in &mut encoders {
            comparison.take(&Compared {
                input: (stroke, *modes),
                app: bytes_of_a_modifier((key, stroke.phase), *modes),
                reference: encoded(encoder, &event),
            });
        }
    }
    comparison.end();
}

fn is_told_in_a_sequence(compared: &Compared<(&'static str, Modes)>) -> bool {
    let flags = compared.input.1.keyboard_flags;
    flags & FLAGS_THAT_TELL_A_TEXT_IN_A_SEQUENCE == FLAGS_THAT_TELL_A_TEXT_IN_A_SEQUENCE
}

#[test]
fn a_confirmed_composition_has_the_form_of_the_reference() {
    let mut comparison = Comparison::with(vec![KnownDifference {
        name: "a composition is a sequence without a key with the flags 8 and 16",
        covers: is_told_in_a_sequence,
    }]);
    let mut encoders = encoders_of_every_value_of_the_modes();
    for text in ["한", "한글"] {
        let mut event = key::Event::new().unwrap();
        event
            .set_action(key::Action::Press)
            .set_key(key::Key::Unidentified)
            .set_utf8(Some(text));
        for (modes, encoder) in &mut encoders {
            comparison.take(&Compared {
                input: (text, *modes),
                app: bytes_of_a_text(text, *modes),
                reference: encoded(encoder, &event),
            });
        }
    }
    comparison.end();
}
