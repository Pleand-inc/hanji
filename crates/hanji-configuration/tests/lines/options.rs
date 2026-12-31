#![cfg(test)]

use hanji_configuration::description::CursorShape;
use hanji_configuration::options::{OptionKey, Options, ResumeCommand, StartAgents};
use hanji_configuration::quick_terminal::Edge;
use hanji_configuration::relay::NamedRelay;
use hanji_lisp::{Data, Kind};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::tabs::Command;

use crate::world::{act, acts, assert_the_fault, fault, option, options_of, text, texts};

const MOST_ARGUMENTS: usize = 1_024;
const EDGES: &str = "`top`, `bottom`, `left` or `right`";
const SHARE_OF_THE_SCREEN: &str = "a number from 10 to 100 with `%` after it";
const FORMS_OF_A_RELAY: &str = "the name of a host without a path or a port, such as \
                                `relay.example.org`, alone or with `wss://` before it, \
                                or `off` for none";
#[cfg(windows)]
const FORMS_OF_A_FOLDER: &str = "an absolute path, such as `C:/work`, or one that starts with `~`";
#[cfg(not(windows))]
const FORMS_OF_A_FOLDER: &str = "an absolute path, or one that starts with `~/`";

fn command(words: &[&str]) -> Command {
    Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    }
}

fn line_with_arguments(count: usize) -> String {
    format!("set new-tab-command run{}", " a".repeat(count))
}

#[test]
fn each_option_takes_its_value_from_a_line() {
    let options = options_of(
        "set new-tab-folder ~/work\n\
         set new-tab-command codex\n\
         set new-tab-resume-command codex resume {session}\n\
         set start-agents at-once\n\
         set start-maximised on\n\
         set notifications off\n\
         set font-families Hack Menlo\n\
         set font-size 15\n\
         set window-padding-x 12\n\
         set bright-bold on\n\
         set opacity 0.9\n\
         set cursor-shape bar\n\
         set cursor-blink on\n\
         set copy-on-select off\n\
         set option-key characters\n\
         set quick-terminal-position left\n\
         set quick-terminal-size 25%\n\
         set quick-terminal-autohide off\n\
         set relay relay.example.org",
    );

    assert_eq!(
        options,
        Options {
            new_tab_folder: Some("~/work".to_owned()),
            new_tab_command: Some(command(&["codex"])),
            new_tab_resume_command: Some(ResumeCommand::Is(command(&[
                "codex",
                "resume",
                "{session}"
            ]))),
            start_agents: Some(StartAgents::AtOnce),
            start_maximised: Some(true),
            notifications: Some(false),
            font_families: Some(vec!["Hack".to_owned(), "Menlo".to_owned()]),
            font_size: Some(15.0),
            window_padding_x: Some(12.0),
            bright_bold: Some(true),
            opacity: Some(0.9),
            cursor_shape: Some(CursorShape::Bar),
            cursor_blinks: Some(true),
            copies_on_select: Some(false),
            option_key: Some(OptionKey::Characters),
            quick_terminal_position: Some(Edge::Left),
            quick_terminal_size: Some(25.0),
            quick_terminal_autohide: Some(false),
            relay: RelayHost::named_by("relay.example.org").map(NamedRelay::Is),
            ..Options::default()
        }
    );
}

#[test]
fn an_option_with_two_or_three_values_takes_each() {
    let options = options_of(
        "set start-agents when-shown\n\
         set start-maximised off\n\
         set notifications on\n\
         set bright-bold off\n\
         set cursor-shape underline\n\
         set cursor-blink off\n\
         set copy-on-select on\n\
         set option-key alt\n\
         set quick-terminal-position top\n\
         set quick-terminal-autohide on",
    );

    assert_eq!(
        options,
        Options {
            start_agents: Some(StartAgents::WhenShown),
            start_maximised: Some(false),
            notifications: Some(true),
            bright_bold: Some(false),
            cursor_shape: Some(CursorShape::Underline),
            cursor_blinks: Some(false),
            copies_on_select: Some(true),
            option_key: Some(OptionKey::Alt),
            quick_terminal_position: Some(Edge::Top),
            quick_terminal_autohide: Some(true),
            ..Options::default()
        }
    );
    assert_eq!(
        options_of("set cursor-shape block").cursor_shape,
        Some(CursorShape::Block)
    );
    for (word, edge) in [("bottom", Edge::Bottom), ("right", Edge::Right)] {
        let options = options_of(&format!("set quick-terminal-position {word}"));
        assert_eq!(options.quick_terminal_position, Some(edge));
    }
}

#[test]
fn a_text_in_quotes_stands_beside_one_without() {
    assert_eq!(
        act("set font-families \"Hack\" Menlo"),
        option("font-families", texts(&["Hack", "Menlo"]))
    );
}

#[test]
fn the_word_off_alone_takes_the_resume_command_away() {
    assert_eq!(
        acts("set new-tab-command codex\nset new-tab-resume-command off"),
        [
            option("new-tab-command", texts(&["codex"])),
            option("new-tab-resume-command", Data::Boolean(false)),
        ]
    );
    assert_eq!(
        act("set new-tab-resume-command off now"),
        option("new-tab-resume-command", texts(&["off", "now"]))
    );
}

#[test]
fn the_relay_is_the_text_of_its_line_or_none_by_the_word_off() {
    for relay in ["relay.example.org", "wss://Relay.Example.org"] {
        assert_eq!(
            act(&format!("set relay {relay}")),
            option("relay", text(relay))
        );
    }
    assert_eq!(act("set relay off"), option("relay", Data::Boolean(false)));
}

#[test]
fn a_value_that_the_option_does_not_take_is_told_with_what_it_takes() {
    for (name, value, taken) in [
        ("new-tab-folder", "work", FORMS_OF_A_FOLDER),
        ("start-agents", "now", "`when-shown` or `at-once`"),
        ("start-maximised", "full", "`on` or `off`"),
        ("notifications", "yes", "`on` or `off`"),
        ("bright-bold", "1", "`on` or `off`"),
        ("font-size", "5", "a number from 6 to 72"),
        ("font-size", "73", "a number from 6 to 72"),
        ("font-size", "large", "a number from 6 to 72"),
        ("window-padding-x", "-1", "a number from 0 to 100"),
        ("window-padding-x", "101", "a number from 0 to 100"),
        ("window-padding-x", "wide", "a number from 0 to 100"),
        ("opacity", "0.1", "a number from 0.2 to 1"),
        ("opacity", "1.1", "a number from 0.2 to 1"),
        ("cursor-shape", "box", "`block`, `bar` or `underline`"),
        ("cursor-blink", "1", "`on` or `off`"),
        ("option-key", "meta", "`alt` or `characters`"),
        ("quick-terminal-position", "center", EDGES),
        ("quick-terminal-size", "9%", SHARE_OF_THE_SCREEN),
        ("quick-terminal-size", "101%", SHARE_OF_THE_SCREEN),
        ("quick-terminal-size", "40", SHARE_OF_THE_SCREEN),
        ("quick-terminal-autohide", "yes", "`on` or `off`"),
        ("relay", "https://relay.example.org", FORMS_OF_A_RELAY),
    ] {
        let line = format!("set {name} {value}");
        assert_the_fault(&line, Kind::Value, value);
        assert_eq!(fault(&line).failure.expected, taken, "{line}");
    }
}

#[cfg(windows)]
#[test]
fn a_folder_of_windows_is_written_with_two_backslashes_or_with_a_slash_in_quotes() {
    for (word, folder) in [
        (r#""C:\\my work""#, r"C:\my work"),
        (r#""C:/my work""#, "C:/my work"),
        (r"C:\\work", r"C:\\work"),
        (r"C:\work", r"C:\work"),
    ] {
        let options = options_of(&format!("set new-tab-folder {word}"));
        assert_eq!(options.new_tab_folder.as_deref(), Some(folder), "{word}");
    }
}

#[cfg(windows)]
#[test]
fn a_folder_that_starts_with_a_slash_is_refused_on_windows() {
    let line = "set new-tab-folder /work";
    assert_the_fault(line, Kind::Value, "/work");
    assert_eq!(fault(line).failure.expected, FORMS_OF_A_FOLDER);
}

#[cfg(not(windows))]
#[test]
fn a_folder_of_windows_is_refused_on_macos() {
    let line = r"set new-tab-folder C:\work";
    assert_the_fault(line, Kind::Value, r"C:\work");
    assert_eq!(fault(line).failure.expected, FORMS_OF_A_FOLDER);
}

#[test]
fn a_number_is_digits_with_one_point_among_them_and_one_minus_before_them() {
    for word in [
        "1e1", ".5", "15.", "1.5.2", "+15", "--15", "15pt", "1,5", "-", ".", "１５",
    ] {
        assert_the_fault(&format!("set font-size {word}"), Kind::Value, word);
    }
    assert_eq!(options_of("set font-size 15.5").font_size, Some(15.5));
}

#[test]
fn the_ends_of_the_ranges_are_taken() {
    assert_eq!(options_of("set font-size 6").font_size, Some(6.0));
    assert_eq!(options_of("set font-size 72").font_size, Some(72.0));
    for (word, points) in [("0", 0.0), ("100", 100.0)] {
        let options = options_of(&format!("set window-padding-x {word}"));
        assert_eq!(options.window_padding_x, Some(points));
    }
    assert_eq!(options_of("set opacity 0.2").opacity, Some(0.2));
    assert_eq!(options_of("set opacity 1").opacity, Some(1.0));
    for (word, percent) in [("10%", 10.0), ("33.5%", 33.5), ("100%", 100.0)] {
        let options = options_of(&format!("set quick-terminal-size {word}"));
        assert_eq!(options.quick_terminal_size, Some(percent));
    }
}

#[test]
fn a_command_takes_1024_arguments_and_no_more() {
    let longest = options_of(&line_with_arguments(MOST_ARGUMENTS));
    let arguments = longest.new_tab_command.unwrap().arguments;
    assert_eq!(arguments.len(), MOST_ARGUMENTS);

    let line = format!("{}b", line_with_arguments(MOST_ARGUMENTS + 1));
    assert_the_fault(&line, Kind::Value, "ab");
    let failure = fault(&line).failure;
    assert!(failure.expected.contains("1,024"), "{failure}");
}

#[test]
fn another_count_of_values_is_a_fault() {
    for (line, at) in [
        ("set font-size", "font-size"),
        ("set font-size 15 16", "16"),
        ("set window-padding-x", "window-padding-x"),
        ("set window-padding-x 8 12", "12"),
        ("set new-tab-command", "new-tab-command"),
        ("set new-tab-resume-command", "new-tab-resume-command"),
        ("set font-families", "font-families"),
        ("set notifications on off", "off"),
        ("set new-tab-folder ~/a ~/b", "~/b"),
        ("set quick-terminal-size", "quick-terminal-size"),
        ("set quick-terminal-size 40% 50%", "50%"),
        ("set relay", "relay"),
        (
            "set relay relay.example.org other.example.org",
            "other.example.org",
        ),
    ] {
        assert_the_fault(line, Kind::Arguments, at);
    }
}

#[test]
fn no_line_names_a_table_of_the_colours_of_the_terminals() {
    for name in ["light-colors", "dark-colors"] {
        assert_the_fault(&format!("set {name} #ffffff"), Kind::UnknownName, name);
    }
}
