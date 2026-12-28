#![cfg(test)]

use hanji_configuration::pipe::order::Notification;
use hanji_window::toast::document_of;

const START: &str = r#"<toast><visual><binding template="ToastGeneric">"#;
const END: &str = r#"</binding></visual><audio silent="true"/></toast>"#;

fn texts_of([title, subtitle, text]: [&str; 3]) -> String {
    let document = document_of(&Notification {
        number: 3,
        title: title.to_owned(),
        subtitle: subtitle.to_owned(),
        text: text.to_owned(),
    });
    let texts = document.strip_prefix(START).unwrap();
    texts.strip_suffix(END).unwrap().to_owned()
}

#[test]
fn a_notification_has_its_title_its_place_text_and_its_state_without_a_sound() {
    assert_eq!(
        texts_of(["결제", "payment", "허락 필요"]),
        "<text>결제</text><text>payment</text><text>허락 필요</text>"
    );
}

#[test]
fn a_notification_without_a_place_text_has_two_lines() {
    assert_eq!(
        texts_of(["결제", "", "완료"]),
        "<text>결제</text><text>완료</text>"
    );
}

#[test]
fn the_characters_of_markup_are_written_as_text_in_each_line() {
    assert_eq!(
        texts_of(["a <b>", "c & d", "\"e\" 'f'"]),
        "<text>a &lt;b&gt;</text><text>c &amp; d</text><text>&quot;e&quot; &apos;f&apos;</text>"
    );
}

#[test]
fn a_character_that_xml_cannot_hold_is_left_out_of_each_line() {
    assert_eq!(
        texts_of(["a\u{1b}b", "a\u{1b}b", "a\u{1b}b"]),
        "<text>ab</text><text>ab</text><text>ab</text>"
    );
    assert_eq!(
        texts_of(["a\u{0}\u{1f}\u{fffe}\u{ffff}b", "\u{1b}", "c"]),
        "<text>ab</text><text>c</text>"
    );
}

#[test]
fn a_tab_a_new_line_and_the_characters_beside_the_ones_left_out_stay() {
    assert_eq!(
        texts_of([
            "a\tb\nc\rd",
            " \u{d7ff}\u{e000}\u{fffd}",
            "\u{10000}\u{10ffff}"
        ]),
        "<text>a\tb\nc\rd</text><text> \u{d7ff}\u{e000}\u{fffd}</text><text>\u{10000}\u{10ffff}</text>"
    );
}
