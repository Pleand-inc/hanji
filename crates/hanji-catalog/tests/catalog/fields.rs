#![cfg(test)]

use crate::world::{assert_told, faults_with};

type Naming = (&'static str, &'static str, &'static str);

fn told((path, key, value): Naming, fault: &str) {
    let faults = faults_with(path, value);
    let entry = path.split('/').nth(1).unwrap();
    let number = value.trim_matches(['[', ']', '"']);
    let end = format!("): `{key}` names {number}, which is {fault}");
    assert!(
        faults
            .iter()
            .any(|told| told.starts_with(&format!("{entry} (")) && told.ends_with(&end)),
        "`{end}` of {entry} is not among {faults:#?}"
    );
}

#[test]
fn a_number_of_another_list_is_named_with_its_entry_and_its_field() {
    let namings = [
        ("services/G-1/screens", "screens", r#"["P-1"]"#),
        ("screens/V-1/patterns", "patterns", r#"["C-4"]"#),
        ("scenarios/S-1/patterns", "patterns", r#"["V-1"]"#),
        (
            "scenarios/S-1/steps/0/target",
            "steps[0].target",
            r#""P-1""#,
        ),
        ("scenarios/S-1/steps/0/input", "steps[0].input", r#""C-3""#),
        (
            "components/C-3/behavior/takes",
            "behavior.takes",
            r#"["T-size-row"]"#,
        ),
        (
            "components/C-4/structure/slots/rows/allows",
            "structure.slots[0].allows",
            r#"["C-2"]"#,
        ),
        (
            "components/C-4/structure/slots/rows/holds",
            "structure.slots[0].holds",
            r#"["T-size-row"]"#,
        ),
        (
            "components/C-3/structure/tokens",
            "structure.tokens",
            r#"["C-2"]"#,
        ),
        (
            "patterns/P-1/structure/tokens",
            "structure.tokens",
            r#"["C-2"]"#,
        ),
        ("joiningRules/J-1/joins", "joins", r#"["R-4"]"#),
    ];
    for naming in namings {
        told(naming, "a number of another list");
    }
}

#[test]
fn a_number_without_an_entry_is_named_with_its_entry_and_its_field() {
    let namings = [
        ("services/G-1/screens", "screens", r#"["V-9"]"#),
        ("screens/V-1/patterns", "patterns", r#"["P-9"]"#),
        ("scenarios/S-1/patterns", "patterns", r#"["P-9"]"#),
        (
            "scenarios/S-1/steps/0/target",
            "steps[0].target",
            r#""C-29""#,
        ),
        ("scenarios/S-1/steps/0/input", "steps[0].input", r#""R-99""#),
        (
            "components/C-3/behavior/takes",
            "behavior.takes",
            r#"["R-99"]"#,
        ),
        (
            "components/C-4/structure/slots/rows/allows",
            "structure.slots[0].allows",
            r#"["R-99"]"#,
        ),
        (
            "components/C-4/structure/slots/rows/holds",
            "structure.slots[0].holds",
            r#"["C-29"]"#,
        ),
        (
            "components/C-3/structure/tokens",
            "structure.tokens",
            r#"["T-size-knob"]"#,
        ),
        (
            "patterns/P-1/structure/tokens",
            "structure.tokens",
            r#"["T-size-knob"]"#,
        ),
        ("joiningRules/J-1/joins", "joins", r#"["C-29"]"#),
        ("joiningRules/J-1/joins", "joins", r#"["P-9"]"#),
        ("joiningRules/J-1/joins", "joins", r#"["nine"]"#),
    ];
    for naming in namings {
        told(naming, "the number of no entry");
    }
}

#[test]
fn a_rule_about_another_thing_than_a_meaning_is_named_with_its_entry_and_its_field() {
    let namings = [
        (
            "components/C-3/behavior/takes",
            "behavior.takes",
            r#"["R-9"]"#,
        ),
        (
            "components/C-4/structure/slots/rows/allows",
            "structure.slots[0].allows",
            r#"["R-9"]"#,
        ),
        ("scenarios/S-1/steps/0/input", "steps[0].input", r#""R-9""#),
    ];
    for naming in namings {
        told(naming, "no rule about a meaning");
    }
}

#[test]
fn a_component_that_holds_itself_is_named() {
    let slot = |held: &str| {
        let slot = format!(r#"[{{ "name": "inside", "holds": ["{held}"], "allows": [] }}]"#);
        faults_with("components/C-2/structure/slots", &slot)
    };

    assert_eq!(
        slot("C-2"),
        [
            "C-2 (Mark of a state): `structure.slots[0].holds` names C-2, which is the entry \
          itself or holds it"
        ]
    );
    assert_told(
        &slot("C-1"),
        "C-2 (Mark of a state): `structure.slots[0].holds` names C-1, which is the entry itself \
         or holds it",
    );
}
