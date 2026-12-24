#![cfg(test)]

use hanji_engine::terminal::{Color, Rgb, Terminal, ViewerColors};

use crate::reading::{after, after_bytes, cursor_of, look_at, rows_of, terminal_of};

const FIRST_ATTRIBUTES: &str = "\x1B[?62;22;52c";
const LIMIT: usize = 65_536;

const QUERIES: [(&str, &str); 24] = [
    ("\x1B[c", FIRST_ATTRIBUTES),
    ("\x1B[0c", FIRST_ATTRIBUTES),
    ("\x1B[>c", "\x1B[>1;0;0c"),
    (
        "\x1B[>q",
        concat!("\x1BP>|hanji ", env!("CARGO_PKG_VERSION"), "\x1B\\"),
    ),
    ("\x1B[5n", "\x1B[0n"),
    ("\x1B[6n", "\x1B[1;1R"),
    ("\x1B[?7$p", "\x1B[?7;1$y"),
    ("\x1B[?9999$p", "\x1B[?9999;0$y"),
    ("\x1B[4$p", "\x1B[4;2$y"),
    ("\x1B[7$p", "\x1B[7;0$y"),
    ("\x1B[?u", "\x1B[?0u"),
    ("\x1B[18t", "\x1B[8;24;80t"),
    ("\x1BP$qm\x1B\\", "\x1BP1$r0m\x1B\\"),
    ("\x1BP$q q\x1B\\", "\x1BP1$r0 q\x1B\\"),
    ("\x1BP$qr\x1B\\", "\x1BP1$r1;24r\x1B\\"),
    ("\x1BP$qs\x1B\\", "\x1BP0$r\x1B\\"),
    ("\x1BP$q\x1B\\", "\x1BP0$r\x1B\\"),
    ("\x1B]10;?\x1B\\", "\x1B]10;rgb:0a0a/0b0b/ffff\x1B\\"),
    ("\x1B]11;?\x1B\\", "\x1B]11;rgb:1010/2020/3030\x1B\\"),
    ("\x1B]10;?\x07", "\x1B]10;rgb:0a0a/0b0b/ffff\x07"),
    ("\x1B]11;?\x07", "\x1B]11;rgb:1010/2020/3030\x07"),
    (
        "\x1B]7501;?\x1B\\",
        "\x1B]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x1B\\",
    ),
    (
        "\x1B]7501;?\x07",
        "\x1B]7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth\x07",
    ),
    ("\x1B[?0001007$p", "\x1B[?1007;1$y"),
];

fn colors() -> ViewerColors {
    ViewerColors {
        text: Some(Rgb {
            red: 0x0A,
            green: 0x0B,
            blue: 0xFF,
        }),
        background: Some(Rgb {
            red: 0x10,
            green: 0x20,
            blue: 0x30,
        }),
    }
}

fn terminal_with_colors() -> Terminal {
    let mut terminal = terminal_of(80, 24);
    terminal.set_the_colors_of_the_viewer(colors());
    terminal
}

fn replies_to(terminal: &mut Terminal, text: &str) -> String {
    terminal.take(text.as_bytes());
    String::from_utf8(terminal.take_the_replies()).unwrap()
}

fn replies_of_a_new_terminal(text: &str) -> String {
    replies_to(&mut terminal_of(80, 24), text)
}

#[test]
fn each_query_gets_its_reply_and_leaves_the_screen() {
    for (query, reply) in QUERIES {
        let mut terminal = terminal_with_colors();
        assert_eq!(replies_to(&mut terminal, query), reply, "{query:?}");
        assert_eq!(rows_of(&terminal), vec![""; 24], "{query:?}");
        assert_eq!(cursor_of(&terminal), (1, 1), "{query:?}");
    }
}

#[test]
fn the_queries_of_codex_are_answered_in_their_order() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B[?u\x1B[8$p\x1B[?1007$p\x1B[c\x1B[6n"),
        "\x1B[?0u\x1B[8;0$y\x1B[?1007;1$y\x1B[?62;22;52c\x1B[1;1R"
    );
}

#[test]
fn a_color_that_the_caller_did_not_set_gets_no_reply() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B]10;?\x1B\\\x1B]11;?\x1B\\\x1B[c"),
        FIRST_ATTRIBUTES
    );
}

#[test]
fn a_mode_that_is_not_set_is_answered_with_2() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B[?2004$p\x1B[4$p"),
        "\x1B[?2004;2$y\x1B[4;2$y"
    );
}

#[test]
fn each_mode_is_answered_as_it_is_set_and_taken_away() {
    for mode in [
        1, 6, 7, 12, 25, 47, 66, 1000, 1002, 1003, 1004, 1006, 1007, 1047, 1049, 2004, 2026, 2027,
    ] {
        let asked = format!("\x1B[?{mode}h\x1B[?{mode}$p\x1B[?{mode}l\x1B[?{mode}$p");
        assert_eq!(
            replies_of_a_new_terminal(&asked),
            format!("\x1B[?{mode};1$y\x1B[?{mode};2$y")
        );
    }
    assert_eq!(
        replies_of_a_new_terminal("\x1B[4h\x1B[4$p\x1B[4l\x1B[4$p"),
        "\x1B[4;1$y\x1B[4;2$y"
    );
}

#[test]
fn the_mode_that_saves_the_cursor_is_set_while_one_is_saved() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B[?1048$p\x1B[3;3H\x1B[?1048h\x1B[?1048$p"),
        "\x1B[?1048;2$y\x1B[?1048;1$y"
    );
}

#[test]
fn a_cursor_that_was_saved_in_the_first_place_with_the_default_look_counts_as_saved() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B7\x1B[?1048$p\x1B[!p\x1B[?1048$p"),
        "\x1B[?1048;1$y\x1B[?1048;2$y"
    );
}

#[test]
fn a_number_of_a_mode_past_the_limit_is_answered_as_the_limit() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B[?65534$p\x1B[?65537$p"),
        "\x1B[?65534;0$y\x1B[?65535;0$y"
    );
}

#[test]
fn settings_are_answered_as_the_sequences_that_make_them() {
    let made = "\x1B[1;31m\x1B[48;2;1;2;3m\x1B[4 q\x1B[5;10r";
    let asked = "\x1BP$qm\x1B\\\x1BP$q q\x1B\\\x1BP$qr\x1B\\";
    assert_eq!(
        replies_of_a_new_terminal(&format!("{made}{asked}")),
        "\x1BP1$r0;1;31;48:2::1:2:3m\x1B\\\x1BP1$r4 q\x1B\\\x1BP1$r5;10r\x1B\\"
    );
}

#[test]
fn each_value_of_a_look_is_answered() {
    for value in [
        "1",
        "2",
        "3",
        "5",
        "7",
        "8",
        "9",
        "53",
        "4",
        "4:2",
        "4:3",
        "4:4",
        "4:5",
        "30",
        "37",
        "90",
        "97",
        "40",
        "47",
        "100",
        "107",
        "38:5:16",
        "48:5:255",
        "58:5:0",
        "38:2::1:2:3",
        "48:2::1:2:3",
        "58:2::1:2:3",
    ] {
        assert_eq!(
            replies_of_a_new_terminal(&format!("\x1B[{value}m\x1BP$qm\x1B\\")),
            format!("\x1BP1$r0;{value}m\x1B\\")
        );
    }
}

#[test]
fn a_look_is_answered_in_the_order_of_the_table_of_the_looks() {
    let made = "\x1B[58:5:3;38:2::1:2:3;41;4:3;53;9;8;7;5;3;2;1m";
    assert_eq!(
        replies_of_a_new_terminal(&format!("{made}\x1BP$qm\x1B\\")),
        "\x1BP1$r0;1;2;3;5;7;8;9;53;4:3;41;58:5:3;38:2::1:2:3m\x1B\\"
    );
}

#[test]
fn each_shape_of_the_cursor_is_answered() {
    for shape in 0..=6 {
        let replies = replies_of_a_new_terminal(&format!("\x1B[{shape} q\x1BP$q q\x1B\\"));
        assert_eq!(replies, format!("\x1BP1$r{shape} q\x1B\\"));
    }
    assert_eq!(
        replies_of_a_new_terminal("\x1B[3 q\x1B[7 q\x1BP$q q\x1B\\"),
        "\x1BP1$r3 q\x1B\\"
    );
    assert_eq!(
        replies_of_a_new_terminal("\x1B[?12h\x1BP$q q\x1B\\"),
        "\x1BP1$r0 q\x1B\\"
    );
}

#[test]
fn the_place_of_the_cursor_is_counted_from_the_margin_while_places_count_from_it() {
    assert_eq!(
        replies_of_a_new_terminal("\x1B[5;10r\x1B[?6h\x1B[1;1H\x1B[6n\x1B[3;4H\x1B[6n"),
        "\x1B[1;1R\x1B[3;4R"
    );
}

#[test]
fn a_faulty_request_for_a_setting_is_not_repeated() {
    assert_eq!(
        replies_of_a_new_terminal("\x1BP$q; rm -rf ~\n\x1B\\"),
        "\x1BP0$r\x1B\\"
    );
}

#[test]
fn a_query_that_would_hand_something_out_gets_no_reply() {
    let mut terminal = terminal_with_colors();
    let told = "\x1B]2;secret\x1B\\\x1B]8;;secret\x1B\\\x1B]7;file:///secret\x1B\\\
                \x1B]7501;state=done:msg=c2VjcmV0\x1B\\\x1B]52;c;c2VjcmV0\x1B\\";
    for query in [
        "\x1B[21t",
        "\x1B]52;c;?\x1B\\",
        "\x1B]50;?\x1B\\",
        "\x1B[1;1;1;1;24;80*y",
        "\x1BP+q544e\x1B\\",
        "\x1B]7501;?x\x1B\\",
        "\x05",
    ] {
        assert_eq!(
            replies_to(&mut terminal, &format!("{told}{query}")),
            "",
            "{query:?}"
        );
    }
}

#[test]
fn no_reply_holds_a_text_of_the_terminal() {
    let mut terminal = terminal_with_colors();
    let told = "secret\x1B]2;secret\x1B\\\x1B]8;;secret\x1B\\\x1B]7;file:///secret\x1B\\\
                \x1B]7501;state=done:msg=c2VjcmV0\x1B\\";
    terminal.take(told.as_bytes());
    for (query, _) in QUERIES {
        let reply = replies_to(&mut terminal, query);
        assert!(!reply.is_empty() && !reply.contains("secret"), "{query:?}");
    }
}

#[test]
fn replies_past_the_limit_are_dropped_whole() {
    let replies = replies_of_a_new_terminal(&"\x1B[c".repeat(100_000));
    let count = LIMIT / FIRST_ATTRIBUTES.len();
    assert_eq!(replies, FIRST_ATTRIBUTES.repeat(count));
}

#[test]
fn the_replies_that_wait_are_kept_before_a_flood() {
    let replies = replies_of_a_new_terminal(&format!("\x1B[5n\x1B[6n{}", "\x1B[c".repeat(100_000)));
    let others = replies.strip_prefix("\x1B[0n\x1B[1;1R").unwrap();
    assert!(others.len() > LIMIT - 100 && others.len() < LIMIT);
    assert_eq!(others.replace(FIRST_ATTRIBUTES, ""), "");
}

#[test]
fn there_is_room_again_after_the_caller_took_the_replies() {
    let mut terminal = terminal_of(80, 24);
    replies_to(&mut terminal, &"\x1B[c".repeat(100_000));
    assert_eq!(replies_to(&mut terminal, ""), "");
    assert_eq!(replies_to(&mut terminal, "\x1B[c"), FIRST_ATTRIBUTES);
}

#[test]
fn a_dropped_byte_after_escape_in_a_request_and_inside_a_character_changes_nothing() {
    let mut terminal = after_bytes(
        (80, 24),
        b"\x1B\x7F[31m\x1BP$q\0m\x1B\\\xED\x00\x95\x7F\x9C",
    );
    assert_eq!(terminal.take_the_replies(), b"\x1BP1$r0;31m\x1B\\");
    assert_eq!(rows_of(&terminal)[0], "한");
    assert_eq!(look_at(&terminal, 1, 1).text, Color::OfThePalette(1));
}

#[test]
fn a_request_for_a_setting_past_the_limit_of_a_string_gets_no_reply() {
    let request = |bytes: usize| format!("\x1BP$q{}\x1B\\", "x".repeat(bytes - 6));
    assert_eq!(replies_of_a_new_terminal(&request(4_096)), "\x1BP0$r\x1B\\");
    assert_eq!(replies_of_a_new_terminal(&request(4_097)), "");
}

#[test]
fn a_request_that_is_cut_off_gets_no_reply() {
    let mut terminal = after((80, 24), "\x1BP$qm\x07\x18x");
    assert_eq!(terminal.take_the_replies(), b"");
    assert!(!terminal.take_the_bell());
    assert_eq!(rows_of(&terminal)[0], "x");
}
