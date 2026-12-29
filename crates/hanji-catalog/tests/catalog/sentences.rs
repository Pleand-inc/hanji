#![cfg(test)]

use crate::json::Json;
use crate::world::{faults_after, faults_with};

#[test]
fn a_pointer_without_an_entry_is_named_with_its_entry() {
    for (path, entry) in [
        ("components/C-3/use/0", "C-3 (Button)"),
        ("components/C-3/checks/alone/0", "C-3 (Button)"),
        ("patterns/P-1/summary", "P-1 (Window frame)"),
        ("services/G-1/who", "G-1 (hanji)"),
        ("screens/V-1/where", "V-1 (Window)"),
        ("scenarios/S-1/wants", "S-1 (Show another tab)"),
        ("sharedRules/R-4/text", "R-4 (View)"),
        ("joiningRules/J-1/text", "J-1 (Slot and meaning)"),
    ] {
        let faults = faults_after(|catalogue| {
            let points = catalogue.at(&format!("{path}/points")).items();
            points.push(Json::Text("C-12".to_owned()));
        });

        assert_eq!(
            faults,
            [format!(
                "{entry}: a sentence points to C-12, which is no entry"
            )]
        );
    }
}

#[test]
fn a_number_in_a_text_that_its_points_lack_is_named_with_its_entry() {
    for ((path, entry), (text, number)) in [
        (
            ("components/C-4/summary", "C-4 (Agent list)"),
            ("Each row is a C-1.", "C-1"),
        ),
        (
            ("components/C-1/summary", "C-1 (Row of the list)"),
            ("It is T-size-row high.", "T-size-row"),
        ),
        (
            ("scenarios/S-1/wants", "S-1 (Show another tab)"),
            ("They read R-4.", "R-4"),
        ),
    ] {
        let sentence = format!(r#"{{ "text": "{text}", "points": [] }}"#);
        let faults = faults_with(path, &sentence);

        assert_eq!(
            faults,
            [format!(
                "{entry}: a sentence speaks of {number} without a point"
            )]
        );
    }
}

#[test]
fn a_number_in_a_text_that_its_points_hold_is_no_fault() {
    let sentence = r#"{ "text": "In UTF-8, each row is a C-1.", "points": ["C-1"] }"#;
    let faults = faults_with("components/C-4/summary", sentence);

    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn a_pointer_that_the_text_does_not_write_is_no_fault() {
    let sentence = r#"{ "text": "Each row shows one tab.", "points": ["C-1"] }"#;
    let faults = faults_with("components/C-4/summary", sentence);

    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn each_kind_of_sentence_without_a_text_names_its_entry() {
    let of_the_button = |key: &str| format!("C-3 (Button): `{key}`");
    let of_the_frame = |key: &str| format!("P-1 (Window frame): `{key}`");
    for (path, wanted) in [
        ("components/C-3/summary", of_the_button("summary")),
        ("components/C-3/states/0", of_the_button("states[0]")),
        (
            "components/C-3/checks/alone/0",
            of_the_button("checks.alone[0]"),
        ),
        (
            "components/C-3/checks/joined/0",
            of_the_button("checks.joined[0]"),
        ),
        ("patterns/P-1/summary", of_the_frame("summary")),
        ("patterns/P-1/use/0", of_the_frame("use[0]")),
        ("services/G-1/who", "G-1 (hanji): `who`".to_owned()),
        ("services/G-1/what", "G-1 (hanji): `what`".to_owned()),
        ("screens/V-1/where", "V-1 (Window): `where`".to_owned()),
        (
            "scenarios/S-1/wants",
            "S-1 (Show another tab): `wants`".to_owned(),
        ),
        ("sharedRules/R-4/text", "R-4 (View): `text`".to_owned()),
        (
            "joiningRules/J-1/text",
            "J-1 (Slot and meaning): `text`".to_owned(),
        ),
    ] {
        let faults = faults_with(&format!("{path}/text"), r#"" ""#);

        assert_eq!(faults, [format!("{wanted} says nothing")]);
    }

    assert_eq!(
        faults_with("components/C-3/use/0/text", r#""12 - 3.""#),
        [format!("{} says nothing", of_the_button("use[0]"))]
    );
}

#[test]
fn a_list_in_place_of_one_sentence_and_one_in_place_of_a_list_are_named_with_their_entry() {
    let sentence = r#"{ "text": "One tab.", "points": [] }"#;
    let list = format!("[{sentence}]");
    for (path, value, wanted) in [
        (
            "services/G-1/who",
            list.as_str(),
            "G-1 (hanji): the value of `who`",
        ),
        (
            "scenarios/S-1/wants",
            &list,
            "S-1 (Show another tab): the value of `wants`",
        ),
        (
            "sharedRules/R-4/text",
            &list,
            "R-4 (View): the value of `text`",
        ),
        (
            "components/C-3/use",
            sentence,
            "C-3 (Button): the value of `use`",
        ),
        (
            "components/C-3/checks/alone",
            sentence,
            "C-3 (Button): the value of `checks.alone`",
        ),
    ] {
        let faults = faults_with(path, value);

        assert_eq!(faults, [format!("{wanted} does not fit")]);
    }
}
