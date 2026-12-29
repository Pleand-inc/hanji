#![cfg(test)]

use hanji_configuration::relay::RelayHost;
use hanji_lisp::Kind;

use crate::world::{World, failure_of, works};

const PLACE_OF_THE_VALUE: (u32, u32) = (1, 22);

fn setting(relay: &str) -> String {
    format!("(set-options! :relay {relay})")
}

fn named_by_a_scheme_file(relay: &str) -> Option<RelayHost> {
    let settled = works(&setting(&format!("{relay:?}")));
    settled.layers.options.host_of_the_relay()
}

fn named_by_the_lines(lines: &str) -> Option<RelayHost> {
    let world = World::of_hanji(&[("hanjirc", lines)]);
    assert_eq!(world.left_out(), [], "{lines}");
    world.runtime.layers().options.host_of_the_relay()
}

fn assert_is_refused(relay: &str) {
    let failure = failure_of(&setting(&format!("{relay:?}")));

    assert_eq!(failure.kind, Kind::Value, "{relay}: {failure}");
    let place = (failure.place.line, failure.place.column);
    assert_eq!(place, PLACE_OF_THE_VALUE, "{relay}");
    for form in ["the name of a host", "`wss://`", "#f"] {
        assert!(failure.expected.contains(form), "{relay}: {failure}");
    }
}

fn name_of_letters(count: usize) -> String {
    let parts = "a.".repeat(count / 2);
    if count.is_multiple_of(2) {
        format!("{}aa", parts.strip_suffix("a.").unwrap())
    } else {
        format!("{parts}a")
    }
}

#[test]
fn a_name_of_letters_digits_hyphens_and_points_is_a_host() {
    for relay in ["relay.example.org", "relay-2.example.org", "relay"] {
        let host = named_by_a_scheme_file(relay).unwrap();

        assert_eq!(host.as_written(), relay);
    }
}

#[test]
fn the_scheme_and_the_case_of_the_letters_name_no_other_relay() {
    let relay = named_by_a_scheme_file("relay.example.org");

    for (written, host) in [
        ("wss://relay.example.org", "relay.example.org"),
        ("WSS://Relay.Example.org", "Relay.Example.org"),
    ] {
        let named = named_by_a_scheme_file(written);

        assert_eq!(named, relay, "{written}");
        assert_eq!(named.unwrap().as_written(), host);
    }
    assert_ne!(named_by_a_scheme_file("other.example.org"), relay);
}

#[test]
fn another_scheme_a_path_and_a_port_are_refused() {
    for relay in [
        "ws://relay.example.org",
        "http://relay.example.org",
        "https://relay.example.org",
        "relay.example.org/",
        "relay.example.org/group",
        "wss://relay.example.org/other",
        "relay.example.org:443",
        "relay.example.org:8443",
    ] {
        assert_is_refused(relay);
    }
}

#[test]
fn an_address_made_of_numbers_is_refused() {
    for relay in ["192.0.2.1", "[2001:db8::1]", "relay.0x7f", "relay.0X7F"] {
        assert_is_refused(relay);
    }
}

#[test]
fn a_name_whose_last_part_is_a_number_is_refused_and_one_with_a_number_before_it_is_not() {
    for relay in ["relay.7", "relay.example.42", "7", "relay.0x"] {
        assert_is_refused(relay);
    }
    for relay in ["7.example.org", "0x7f.example.org", "relay.7a", "relay.0xg"] {
        assert!(named_by_a_scheme_file(relay).is_some(), "{relay}");
    }
}

#[test]
fn a_text_that_is_no_name_is_refused() {
    for relay in [
        "",
        "wss://",
        "relay example",
        "relay..example.org",
        "relay.example.org.",
        "-relay.example.org",
        "relay-.example.org",
        "my_relay.example.org",
        "중계.example.org",
    ] {
        assert_is_refused(relay);
    }
}

#[test]
fn a_part_has_at_most_63_letters_and_a_name_at_most_253() {
    let with_a_first_part_of = |letters: usize| format!("{}.example.org", "a".repeat(letters));
    for relay in [with_a_first_part_of(63), name_of_letters(253)] {
        assert!(named_by_a_scheme_file(&relay).is_some(), "{relay}");
        let with_the_scheme = format!("wss://{relay}");
        assert!(named_by_a_scheme_file(&with_the_scheme).is_some());
    }
    assert_eq!(name_of_letters(254).len(), 254);
    for relay in [with_a_first_part_of(64), name_of_letters(254)] {
        assert_is_refused(&relay);
    }
}

#[test]
fn false_names_no_relay() {
    let settled = works(&setting("#f"));

    assert_eq!(settled.layers.options.host_of_the_relay(), None);
}

#[test]
fn a_configuration_names_the_relay_of_its_line_and_none_without_one() {
    let relay = named_by_a_scheme_file("relay.example.org");

    assert_eq!(named_by_the_lines("set relay relay.example.org"), relay);
    for lines in ["", "set font-size 15", "set relay off"] {
        assert_eq!(named_by_the_lines(lines), None, "{lines}");
    }
    let off = named_by_the_lines("set relay \"off\"").unwrap();
    assert_eq!(off.as_written(), "off");
}
