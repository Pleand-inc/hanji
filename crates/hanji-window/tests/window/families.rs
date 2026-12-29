#![cfg(test)]

use hanji_window::families::{are_of_one_width, families_in_use};

fn in_use(described: &[&str], installed: &[&str]) -> Vec<String> {
    let described: Vec<String> = described.iter().map(ToString::to_string).collect();
    families_in_use(&described, |family| installed.contains(&family))
}

#[test]
fn letters_are_of_one_width_when_each_is_there_and_as_wide_as_the_others() {
    assert!(are_of_one_width(&[Some(1126), Some(1126), Some(1126)]));
    assert!(!are_of_one_width(&[Some(1126), Some(1126), Some(1125)]));
    assert!(!are_of_one_width(&[Some(1126), None, Some(1126)]));
    assert!(!are_of_one_width(&[None, None]));
}

#[test]
fn without_a_described_family_it_is_cascadia_mono_and_then_consolas() {
    let both = ["Consolas", "Cascadia Mono", "Arial"];
    assert_eq!(in_use(&[], &both), ["Cascadia Mono"]);
    assert_eq!(in_use(&[], &["Consolas", "Arial"]), ["Consolas"]);
    assert_eq!(in_use(&[], &["Arial"]), Vec::<String>::new());
}

#[test]
fn the_described_families_are_used_in_their_order_without_a_missing_one() {
    let installed = ["Cascadia Mono", "Malgun Gothic", "Lucida Console"];
    let described = ["Lucida Console", "Missing", "Malgun Gothic"];
    assert_eq!(
        in_use(&described, &installed),
        ["Lucida Console", "Malgun Gothic"]
    );
    assert_eq!(in_use(&["Missing"], &installed), ["Cascadia Mono"]);
}
