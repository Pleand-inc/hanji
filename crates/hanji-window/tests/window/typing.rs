#![cfg(test)]

use hanji_configuration::pipe::told::{Key, KeyPhase, Letters, Modifier, Modifiers};
use hanji_window::happening::MovedKey;
use hanji_window::places_of_the_keys::Place;
use hanji_window::said::Said;
use hanji_window::typing::{Held, Struck, Typing};

const ESCAPE: u16 = 0x1B;
const SPACE: u16 = 0x20;
const NOTHING: Held = Held {
    shift: false,
    control: false,
    alt: false,
};
const SHIFT: Held = Held {
    shift: true,
    ..NOTHING
};
const CONTROL: Held = Held {
    control: true,
    ..NOTHING
};
const ALT: Held = Held {
    alt: true,
    ..NOTHING
};
const ALT_GR: Held = Held {
    control: true,
    alt: true,
    ..NOTHING
};

fn struck((virtual_key, scan_code): (u16, u8), letter: Option<char>, held: Held) -> Struck {
    Struck {
        key: MovedKey {
            virtual_key,
            place: Place::of(scan_code, false),
            phase: KeyPhase::Press,
            times: 1,
        },
        letter,
        held,
    }
}

fn letter_key(letter: char, scan_code: u8, held: Held) -> Struck {
    let virtual_key = u16::try_from(u32::from(letter)).unwrap();
    struck((virtual_key, scan_code), Some(letter), held)
}

fn in_the_phase(phase: KeyPhase, mut struck: Struck) -> Struck {
    struck.key.phase = phase;
    struck
}

fn units(letter: char) -> Vec<u16> {
    letter.encode_utf16(&mut [0; 2]).to_vec()
}

fn typed(struck: &Struck, letter: char) -> Key {
    let mut typing = Typing::default();
    assert_eq!(typing.strike(struck), []);
    let said: Vec<Said> = units(letter)
        .into_iter()
        .flat_map(|unit| typing.take_a_character(unit))
        .collect();
    match said.as_slice() {
        [Said::Key(key)] => key.clone(),
        other => panic!("one key was awaited, and {other:?} was said"),
    }
}

fn only_key(said: &[Said]) -> &Key {
    match said {
        [Said::Key(key)] => key,
        other => panic!("one key was awaited, and {other:?} was said"),
    }
}

#[test]
fn a_letter_comes_with_the_number_of_its_place_and_its_text() {
    let a_of_a_french_keyboard = letter_key('A', 0x10, NOTHING);
    let expected = Key {
        phase: KeyPhase::Press,
        code: 0x0C,
        modifiers: Modifiers::of(&[]),
        text: "a".to_owned(),
        letters: Letters {
            given: "a".to_owned(),
            without_modifiers: "a".to_owned(),
            with_shift: String::new(),
            with_command: "a".to_owned(),
        },
    };
    assert_eq!(typed(&a_of_a_french_keyboard, 'a'), expected);
}

#[test]
fn a_letter_with_shift_is_given_as_shift_makes_it() {
    let key = typed(&letter_key('1', 0x02, SHIFT), '!');
    assert_eq!(key.text, "!");
    assert_eq!(key.modifiers, Modifiers::of(&[Modifier::Shift]));
    assert_eq!(key.letters.without_modifiers, "1");
    assert_eq!(key.letters.with_shift, "!");
}

#[test]
fn control_with_a_letter_gives_no_text() {
    let key = typed(&letter_key('C', 0x2E, CONTROL), '\u{3}');
    assert_eq!(key.code, 0x08);
    assert_eq!(key.modifiers, Modifiers::of(&[Modifier::Control]));
    assert_eq!(key.text, "");
    assert_eq!(key.letters.without_modifiers, "c");
}

#[test]
fn alt_with_a_letter_gives_the_bit_of_option_and_no_text() {
    let key = typed(&letter_key('B', 0x30, ALT), 'b');
    assert_eq!(key.code, 0x0B);
    assert_eq!(key.modifiers, Modifiers::of(&[Modifier::Option]));
    assert_eq!(key.text, "");
    assert_eq!(key.letters.without_modifiers, "b");
}

#[test]
fn a_sign_made_with_alt_gr_is_a_text_without_control_and_option() {
    let key = typed(&letter_key('Q', 0x10, ALT_GR), '@');
    assert_eq!(key.text, "@");
    assert_eq!(key.modifiers, Modifiers::of(&[]));
}

#[test]
fn a_letter_of_two_halves_is_one_text() {
    assert_eq!(typed(&letter_key('A', 0x1E, NOTHING), '😀').text, "😀");
}

#[test]
fn a_key_without_a_letter_is_said_at_once_and_its_control_character_is_dropped() {
    let mut typing = Typing::default();
    let escape = struck((ESCAPE, 0x01), Some('\u{1B}'), NOTHING);
    let said = typing.strike(&escape);
    let key = only_key(&said);
    assert_eq!((key.code, key.text.as_str()), (0x35, ""));
    assert_eq!(typing.take_a_character(ESCAPE), []);
}

#[test]
fn a_key_whose_letter_does_not_come_is_said_when_the_next_thing_happens() {
    let control_and_1 = letter_key('1', 0x02, CONTROL);
    let mut typing = Typing::default();
    typing.strike(&control_and_1);
    assert!(typing.waits_for_a_letter());
    assert_eq!(only_key(&typing.settle()).code, 0x12);
    assert!(!typing.waits_for_a_letter());
    assert_eq!(typing.settle(), []);

    typing.strike(&control_and_1);
    let next = in_the_phase(KeyPhase::Release, control_and_1);
    let phases: Vec<KeyPhase> = typing
        .strike(&next)
        .iter()
        .map(|said| only_key(std::slice::from_ref(said)).phase)
        .collect();
    assert_eq!(phases, [KeyPhase::Press, KeyPhase::Release]);
}

#[test]
fn a_held_key_is_said_again_and_ends_with_one_release() {
    let j = letter_key('J', 0x24, NOTHING);
    let mut typing = Typing::default();
    let phases: Vec<KeyPhase> = [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Repeat]
        .into_iter()
        .map(|phase| {
            typing.strike(&in_the_phase(phase, j));
            only_key(&typing.take_a_character(units('j')[0])).phase
        })
        .collect();
    assert_eq!(
        phases,
        [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Repeat]
    );
    let release = in_the_phase(KeyPhase::Release, j);
    let said = typing.strike(&release);
    let released = only_key(&said);
    assert_eq!(
        (released.phase, released.text.as_str()),
        (KeyPhase::Release, "")
    );
    assert_eq!(typing.strike(&release), []);
}

#[test]
fn a_held_key_that_windows_tells_three_times_in_one_message_is_said_three_times() {
    let three_times = |mut struck: Struck| {
        struck.key.times = 3;
        struck
    };
    let phases_and_texts = |said: &[Said]| -> Vec<(KeyPhase, String)> {
        said.iter()
            .map(|said| only_key(std::slice::from_ref(said)))
            .map(|key| (key.phase, key.text.clone()))
            .collect()
    };
    let each_time = |text: &str| {
        [KeyPhase::Press, KeyPhase::Repeat, KeyPhase::Repeat].map(|phase| (phase, text.to_owned()))
    };

    let mut typing = Typing::default();
    let j = three_times(letter_key('J', 0x24, NOTHING));
    assert_eq!(typing.strike(&j), []);
    let with_a_letter = typing.take_a_character(units('j')[0]);
    assert_eq!(phases_and_texts(&with_a_letter), each_time("j"));

    let escape = three_times(struck((ESCAPE, 0x01), None, NOTHING));
    let without_a_letter = typing.strike(&escape);
    assert_eq!(phases_and_texts(&without_a_letter), each_time(""));

    typing.strike(&j);
    assert_eq!(phases_and_texts(&typing.settle()), each_time(""));
}

#[test]
fn a_key_that_made_a_dead_character_is_not_said() {
    let dead = letter_key('^', 0x1A, NOTHING);
    let mut typing = Typing::default();
    typing.strike(&dead);
    typing.drop_the_dead_key();
    assert_eq!(typing.settle(), []);
    assert_eq!(typing.strike(&in_the_phase(KeyPhase::Release, dead)), []);
}

#[test]
fn a_finished_syllable_is_a_text_before_the_key_that_finished_it() {
    let mut typing = Typing::default();
    let syllable = typing.take_a_character(units('글')[0]);
    assert_eq!(syllable, [Said::Text("글".to_owned())]);
    let space = struck((SPACE, 0x39), Some(' '), NOTHING);
    assert_eq!(typing.strike(&space), []);
    let said = typing.take_a_character(SPACE);
    let key = only_key(&said);
    assert_eq!((key.code, key.text.as_str()), (0x31, " "));
}

#[test]
fn enter_that_finishes_a_syllable_is_said_once_after_it() {
    let mut typing = Typing::default();
    let enter = struck((0x0D, 0x1C), Some('\r'), NOTHING);
    let said: Vec<Said> = [
        typing.take_a_character(units('한')[0]),
        typing.strike(&enter),
        typing.take_a_character(0x0D),
    ]
    .concat();
    match said.as_slice() {
        [Said::Text(text), Said::Key(key)] => {
            assert_eq!((text.as_str(), key.code), ("한", 0x24));
        }
        other => panic!("a text and a key were awaited, and {other:?} was said"),
    }
}

#[test]
fn a_key_without_a_number_says_nothing_but_its_letter() {
    let without_a_number = letter_key('/', 0x73, NOTHING);
    let mut typing = Typing::default();
    assert_eq!(typing.strike(&without_a_number), []);
    assert_eq!(
        typing.take_a_character(units('/')[0]),
        [Said::Text("/".to_owned())]
    );
}
