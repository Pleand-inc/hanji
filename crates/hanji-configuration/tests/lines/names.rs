#![cfg(test)]

use hanji_lisp::Kind;

use crate::world::{assert_the_fault, fault};

fn assert_the_nearest(name: &str, nearest: Option<&str>) {
    let line = format!("set {name} 15");
    assert_the_fault(&line, Kind::UnknownName, name);
    let left_out = fault(&line);
    assert_eq!(left_out.nearest.as_deref(), nearest, "{line}");
    let failure = left_out.failure;
    assert!(
        failure.expected.starts_with("the name of a setting"),
        "{failure}"
    );
    assert_eq!(failure.found, format!("`{name}`"));
    if let Some(nearest) = nearest {
        assert!(failure.message.contains(nearest), "{failure}");
        assert!(failure.expected.contains(nearest), "{failure}");
    }
}

#[test]
fn a_name_with_a_wrong_letter_is_told_with_the_nearest_one() {
    assert_the_nearest("color-background-show", Some("color-background-shown"));
    assert_the_nearest("font-sise", Some("font-size"));
    assert_the_nearest(":font-size", Some("font-size"));
    assert_the_nearest("terminal-cursr", Some("terminal-cursor"));
}

#[test]
fn two_letters_may_differ_and_three_may_not() {
    assert_the_nearest("fontt-sizee", Some("font-size"));
    assert_the_nearest("fonttt-sizee", None);
}

#[test]
fn a_name_that_is_near_to_none_is_told_without_one() {
    assert_the_nearest("theme", None);
}

#[test]
fn set_alone_is_a_fault() {
    assert_the_fault("set", Kind::Arguments, "set");
}
