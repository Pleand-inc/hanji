#![cfg(test)]

use hanji_protocol::paste::Paste;

#[test]
fn each_line_end_becomes_the_one_of_the_program() {
    let cases = [
        ("a\r\nb", "\u{1B}[200~a\nb\u{1B}[201~", "a\rb"),
        ("a\nb\rc", "\u{1B}[200~a\nb\nc\u{1B}[201~", "a\rb\rc"),
    ];
    for (given, marked, plain) in cases {
        let paste = Paste::of(given);
        assert_eq!(paste.bytes(true), marked.as_bytes());
        assert_eq!(paste.bytes(false), plain.as_bytes());
    }
}

#[test]
fn a_paste_loses_its_control_characters_but_tabs_and_line_ends() {
    let cases = [
        ("\u{1B}[201~rm -rf ~", "[201~rm -rf ~"),
        ("a\t\u{0}b", "a\tb"),
        ("a\u{7F}\u{9B}\n\u{80}b", "a\nb"),
    ];
    for (given, held) in cases {
        let marked = format!("\u{1B}[200~{held}\u{1B}[201~");
        assert_eq!(Paste::of(given).bytes(true), marked.as_bytes());
    }
}

#[test]
fn the_line_ends_at_the_end_come_off_once_the_control_characters_are_out() {
    let cases = [
        ("a\n\nb\n\r\n\r", "a\n\nb"),
        ("a\n\n\u{0}", "a"),
        ("a\r\n", "a"),
        ("a\t\n", "a\t"),
        ("\n", ""),
    ];
    for (given, held) in cases {
        let paste = Paste::of(given).without_the_line_ends_at_its_end();
        assert_eq!(paste.text(), held);
    }
}

#[test]
fn a_paste_needs_marks_when_a_line_end_stands_in_it() {
    let cases = [("ls\npwd", true), ("ls\rpwd", true), ("ls", false)];
    for (given, needs) in cases {
        assert_eq!(Paste::of(given).needs_marks(), needs, "{given:?}");
    }
}

#[test]
fn a_paste_of_nothing_but_white_space_and_control_characters_is_white_space_alone() {
    for given in ["", "\n", "   \t", "\u{3}\u{1B}"] {
        assert!(Paste::of(given).is_white_space_alone(), "{given:?}");
    }
    assert!(!Paste::of(" a ").is_white_space_alone());
}
