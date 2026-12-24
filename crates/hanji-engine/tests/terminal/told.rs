#![cfg(test)]

use hanji_engine::terminal::{Place, Rgb, Status, StatusRecord, Terminal, ViewerColors};

use crate::reading::{after, row_of, terminal_of};

fn title_after(text: &str) -> String {
    after((80, 24), text).title().to_owned()
}

fn directory_of(terminal: &Terminal) -> Option<(&str, &str)> {
    terminal
        .directory()
        .map(|directory| (directory.host(), directory.path()))
}

fn copied_after(text: &str) -> Option<String> {
    after((80, 24), text).take_the_copied_text()
}

fn sequences_that_copy_nothing() -> Vec<String> {
    let text_of_a_byte_too_many = format!("c;{}YWE=", "YWFh".repeat(333_333));
    [
        "p;7ZWc",
        "s;7ZWc",
        "pc;7ZWc",
        "c;?",
        "c;",
        "c;\u{85}",
        "c;***",
        "c;/w==",
        "7ZWc",
        &text_of_a_byte_too_many,
    ]
    .map(|text| format!("\x1B]52;{text}\x1B\\"))
    .to_vec()
}

fn string_of(opening: &str, bytes_from_its_opening_to_its_end: usize, end: &str) -> String {
    let filling = bytes_from_its_opening_to_its_end - opening.len() - end.len();
    format!("{opening}{}{end}", "a".repeat(filling))
}

#[test]
fn both_sequences_set_the_title() {
    let mut terminal = after((80, 24), "\x1B]0;one\x1B\\");
    assert_eq!(terminal.title(), "one");
    terminal.take(b"\x1B]2;two\x1B\\");
    assert_eq!(terminal.title(), "two");
}

#[test]
fn a_new_terminal_has_no_title_and_an_empty_one_can_be_set() {
    assert_eq!(title_after(""), "");
    assert_eq!(title_after("\x1B]2;one\x1B\\\x1B]2;\x1B\\"), "");
}

#[test]
fn a_title_is_cut_after_the_last_whole_character_that_fits() {
    let letters = "a".repeat(1_023);
    assert_eq!(title_after(&format!("\x1B]2;{letters}한\x1B\\")), letters);
    assert_eq!(
        title_after(&format!("\x1B]2;{letters}bc\x1B\\")),
        format!("{letters}b")
    );
}

#[test]
fn a_character_of_several_code_points_is_not_cut_in_a_title() {
    for character in ["e\u{301}", "\u{1112}\u{1161}\u{11AB}", "🇰🇷", "🧑\u{200D}🚀"] {
        let whole = format!("{}{character}", "a".repeat(1_024 - character.len()));
        assert_eq!(title_after(&format!("\x1B]2;{whole}\x1B\\")), whole);
        let letters = "a".repeat(1_025 - character.len());
        assert_eq!(
            title_after(&format!("\x1B]2;{letters}{character}\x1B\\")),
            letters
        );
    }
}

#[test]
fn control_characters_are_taken_out_of_a_title() {
    assert_eq!(title_after("\x1B]0;a\nb\x1B\\"), "ab");
    assert_eq!(title_after("\x1B]2;a\u{9C}b\x1B\\"), "ab");
}

#[test]
fn a_title_that_is_not_text_leaves_the_one_before() {
    for title in [&b"\xFF"[..], b"a\x9Cb"] {
        let mut terminal = after((80, 24), "\x1B]2;one\x1B\\\x1B]2;");
        terminal.take(title);
        terminal.take(b"\x1B\\");
        assert_eq!(terminal.title(), "one", "{title:?}");
        assert_eq!(row_of(&terminal, 1), "");
    }
}

#[test]
fn a_title_that_is_cut_off_or_past_the_limit_of_a_string_leaves_the_one_before() {
    let one = "\x1B]2;one\x1B\\";
    assert_eq!(title_after(&format!("{one}\x1B]2;two\x1B[1mx")), "one");
    assert_eq!(title_after(&format!("{one}\x1B]2;two\x18m")), "one");
    let title = |bytes: usize| format!("{one}\x1B]2;{}\x1B\\", "x".repeat(bytes - 6));
    assert_eq!(title_after(&title(4_096)), "x".repeat(1_024));
    assert_eq!(title_after(&title(4_097)), "one");
}

#[test]
fn a_title_that_ends_with_bel_rings_no_bell() {
    let mut terminal = after((80, 24), "\x1B]2;two\x07");
    assert_eq!(terminal.title(), "two");
    assert!(!terminal.take_the_bell());
}

#[test]
fn a_directory_with_a_korean_name_is_decoded() {
    let terminal = after(
        (80, 24),
        "\x1B]7;file://mac.local/Users/a/%ED%95%9C%20b\x1B\\",
    );
    assert_eq!(
        directory_of(&terminal),
        Some(("mac.local", "/Users/a/한 b"))
    );
}

#[test]
fn a_faulty_address_leaves_the_directory() {
    let long_path = format!("file:///{}", "a".repeat(1_024));
    for address in [
        "http://mac.local/a",
        long_path.as_str(),
        "file:///a%FF",
        "file:///tmp/a%0Ab",
        "file://mac%FF/a",
        "file://mac%0A/a",
        "file://mac.local/Users/a/100%",
        "file:///a%4",
        "file:///a%G0",
        "file:///a%0G",
        "file://mac.local",
        "/a",
    ] {
        let text = format!("\x1B]7;file:///tmp\x1B\\\x1B]7;{address}\x1B\\");
        let terminal = after((80, 24), &text);
        assert_eq!(directory_of(&terminal), Some(("", "/tmp")), "{address}");
    }
}

#[test]
fn a_path_of_1024_bytes_is_taken_however_long_its_address_is() {
    let path = format!("/{}", "é".repeat(511));
    let address = format!("/{}", "%c3%A9".repeat(511));
    let terminal = after((80, 24), &format!("\x1B]7;file://{address}a\x1B\\"));
    assert_eq!(
        directory_of(&terminal),
        Some(("", format!("{path}a").as_str()))
    );
}

#[test]
fn an_address_without_a_host_gives_an_empty_one() {
    let terminal = after((80, 24), "\x1B]7;file:///Users/a/b\x1B\\");
    assert_eq!(directory_of(&terminal), Some(("", "/Users/a/b")));
}

#[test]
fn the_folder_of_another_computer_is_told_as_it_was_sent() {
    let terminal = after((80, 24), "\x1B]7;file://elsewhere.example/no/such\x1B\\");
    assert_eq!(
        directory_of(&terminal),
        Some(("elsewhere.example", "/no/such"))
    );
}

#[test]
fn a_program_copies_with_and_without_the_name_of_the_clipboard() {
    assert_eq!(copied_after("\x1B]52;c;7ZWc\x1B\\"), Some("한".to_owned()));
    assert_eq!(copied_after("\x1B]52;;7ZWc\x1B\\"), Some("한".to_owned()));
}

#[test]
fn the_last_copied_text_is_handed_out_once() {
    let mut terminal = after((80, 24), "\x1B]52;c;7ZWc\x1B\\\x1B]52;c;YQ==\x1B\\");
    assert_eq!(terminal.take_the_copied_text(), Some("a".to_owned()));
    assert_eq!(terminal.take_the_copied_text(), None);
}

#[test]
fn what_is_no_text_for_the_clipboard_copies_nothing_and_leaves_the_text_that_waits() {
    for sequence in sequences_that_copy_nothing() {
        let start: String = sequence.chars().take(20).collect();
        let copied = copied_after(&sequence);
        assert_eq!(copied.map(|text| text.len()), None, "{start:?}");
        let copied = copied_after(&format!("\x1B]52;c;7ZWc\x1B\\{sequence}"));
        assert!(copied.as_deref() == Some("한"), "{start:?}");
    }
}

#[test]
fn a_text_of_a_million_bytes_is_copied() {
    let first_letters = "YWFh".repeat(333_333);
    let text = copied_after(&format!("\x1B]52;c;{first_letters}YQ==\x1B\\")).unwrap();
    assert!(text.len() == 1_000_000 && text.chars().all(|letter| letter == 'a'));
}

#[test]
fn control_characters_are_taken_out_of_the_data_of_a_copied_text() {
    for controls in ["\r\n", "\0", "\x7F", "\u{85}"] {
        let copied = copied_after(&format!("\x1B]52;c;7Z{controls}Wc\x1B\\"));
        assert_eq!(copied.as_deref(), Some("한"), "{controls:?}");
    }
}

#[test]
fn a_clipboard_and_a_dcs_that_are_too_long_do_nothing_and_what_follows_is_shown() {
    let clipboard = string_of("\x1B]52;c;", 1_400_001, "\x07");
    let request_for_a_setting = string_of("\x1BP$q", 4_097, "\x1B\\");
    for string in [clipboard, request_for_a_setting] {
        let mut terminal = after((80, 24), &format!("{string}x"));
        assert!(terminal.take_the_copied_text().is_none());
        assert_eq!(terminal.take_the_replies(), b"");
        assert_eq!(row_of(&terminal, 1), "x");
    }
}

#[test]
fn a_link_and_a_status_of_4096_bytes_are_taken_and_longer_ones_and_an_unknown_dcs_are_not() {
    let link = |address: &str, bytes: usize| {
        string_of("\x1B]8;unknown=", bytes, &format!(";{address}\x1B\\"))
    };
    let status = |status: &str, bytes: usize| {
        string_of(
            &format!("\x1B]7501;state={status}:unknown="),
            bytes,
            "\x1B\\",
        )
    };
    let text = [
        link("https://one", 4_096),
        status("working", 4_096),
        link("https://two", 4_097),
        status("done", 4_097),
        string_of("\x1BP+q", 4_097, "\x1B\\"),
        "x".to_owned(),
    ]
    .concat();
    let terminal = after((80, 24), &text);
    assert_eq!(row_of(&terminal, 1), "x");
    let link = terminal.link_at(Place { row: 0, column: 0 }).unwrap();
    assert_eq!(terminal.address_of_the_link(link), Some("https://one"));
    let statuses: Vec<Status> = terminal
        .status_records()
        .iter()
        .map(StatusRecord::status)
        .collect();
    assert_eq!(statuses, [Status::Working]);
}

#[test]
fn many_bells_are_told_as_one() {
    let mut terminal = after((80, 24), &"\x07".repeat(1_000));
    assert!(terminal.take_the_bell());
    assert!(!terminal.take_the_bell());
}

#[test]
fn a_full_reset_leaves_what_belongs_to_the_caller() {
    let mut terminal = terminal_of(80, 24);
    terminal.set_the_colors_of_the_viewer(ViewerColors {
        text: None,
        background: Some(Rgb {
            red: 1,
            green: 2,
            blue: 3,
        }),
    });
    terminal.take(b"\x1B[c\x07\x1B]52;c;YQ==\x1B\\\x1Bc\x1B]11;?\x1B\\");
    assert_eq!(
        terminal.take_the_replies(),
        b"\x1B[?62;22;52c\x1B]11;rgb:0101/0202/0303\x1B\\"
    );
    assert!(terminal.take_the_bell());
    assert_eq!(terminal.take_the_copied_text(), Some("a".to_owned()));
}

#[test]
fn a_full_reset_takes_the_title_the_directory_the_links_and_the_statuses_away() {
    let told = "\x1B]2;one\x1B\\\x1B]7;file:///tmp\x1B\\\x1B]7501;state=done\x1B\\\
                \x1B]8;;https://example.com\x1B\\a";
    let terminal = after((80, 24), &format!("{told}\x1Bcb"));
    assert_eq!(terminal.title(), "");
    assert_eq!(terminal.directory(), None);
    assert!(terminal.status_records().is_empty());
    let first = Place { row: 0, column: 0 };
    assert_eq!(terminal.link_at(first), None);
}
