#![cfg(test)]

use hanji_engine::unicode::Form;
use hanji_window::signs::{Sign, other_family_for, signs_in};

const GEAR: char = '\u{2699}';

fn forms_in(text: &str) -> Vec<(&str, Form)> {
    signs_in(text)
        .into_iter()
        .map(|sign| (text.get(sign.place).unwrap(), sign.form))
        .collect()
}

fn family_for(form: Form, families: &[&str]) -> Option<String> {
    let sign = Sign {
        place: 0..3,
        character: GEAR,
        form,
    };
    let families: Vec<String> = families.iter().map(ToString::to_string).collect();
    other_family_for(&sign, &families, |family, character| {
        character == GEAR && family.starts_with("Gear")
    })
}

#[test]
fn each_sign_of_a_text_is_found_at_its_place_with_the_form_that_it_has() {
    assert_eq!(
        forms_in("설정 \u{2699} \u{2B50}\u{FE0E}, \u{2B50} \u{2699}\u{FE0F}"),
        [
            ("\u{2699}", Form::Text),
            ("\u{2B50}\u{FE0E}", Form::Text),
            ("\u{2B50}", Form::Emoji),
            ("\u{2699}\u{FE0F}", Form::Emoji),
        ]
    );
}

#[test]
fn a_sign_keeps_the_character_that_its_glyph_is_looked_up_for() {
    let signs = signs_in("\u{2733}\u{FE0E}");
    assert_eq!(signs[0].character, '\u{2733}');
}

#[test]
fn an_emoji_of_several_characters_is_one_sign() {
    for text in [
        "\u{261D}\u{1F3FD}",
        "\u{2764}\u{FE0F}\u{200D}\u{1F525}",
        "1\u{FE0F}\u{20E3}",
    ] {
        assert_eq!(forms_in(text), [(text, Form::Emoji)], "{text}");
    }
}

#[test]
fn letters_and_a_text_of_ascii_hold_no_sign() {
    assert_eq!(forms_in("a1#"), []);
    assert_eq!(forms_in("한글 a\u{FE0E} 1#"), []);
    assert_eq!(forms_in("1\u{FE0E}#\u{FE0E}"), []);
}

#[test]
fn a_sign_drawn_as_text_stays_in_the_family_of_the_text_when_that_has_it() {
    assert_eq!(family_for(Form::Text, &["Gear One", "Gear Two"]), None);
}

#[test]
fn a_sign_drawn_as_text_takes_the_first_other_family_that_has_it() {
    let families = ["Letters", "Gear One", "Gear Two"];
    assert_eq!(
        family_for(Form::Text, &families).as_deref(),
        Some("Gear One")
    );
}

#[test]
fn a_sign_drawn_as_text_that_no_family_has_takes_the_family_of_the_signs_of_windows() {
    assert_eq!(
        family_for(Form::Text, &["Letters"]).as_deref(),
        Some("Segoe UI Symbol")
    );
}

#[test]
fn a_sign_drawn_as_an_emoji_takes_the_family_of_the_emoji_also_where_the_text_has_it() {
    assert_eq!(
        family_for(Form::Emoji, &["Gear One"]).as_deref(),
        Some("Segoe UI Emoji")
    );
}
