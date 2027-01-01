#![cfg(test)]

use hanji_catalog::lists::ListName;
use hanji_configuration::names::PartName;

use crate::world::{
    assert_told, committed, default_configuration, faults_after, faults_with,
    faults_with_the_default, shipped_with,
};

const PART_OF_THE_LIST: &str = "(define-part :agent-list agent-list-of)";

#[test]
fn the_committed_functions_are_defined_and_called_and_set_the_parts() {
    let catalogue = committed();
    let default = default_configuration();
    let mut functions = Vec::new();
    let mut count_of_examples = 0;

    for (entry, piece) in catalogue.pieces() {
        let function = piece.defined_function().unwrap().to_owned();
        assert!(default.names.contains(&function), "{entry}");
        for name in piece.names_of_examples() {
            if entry.list == ListName::Components {
                let example = default.example(&name).unwrap();
                assert!(example.calls.contains(&function), "{name}");
                count_of_examples += 1;
            }
        }
        functions.push((entry.number.unwrap(), function));
    }

    let set_to = |part: PartName| {
        let mut parts = default.parts.iter();
        let part = parts.find(|held| held.name == part).unwrap();
        let mut owners = functions.iter();
        let owner = owners.find(|(_, function)| part.functions.contains(function));
        owner.unwrap().0.as_str()
    };
    assert_eq!(functions.len(), 15);
    assert_eq!(count_of_examples, 56);
    assert_eq!(default.parts.len(), 6);
    assert_eq!(
        [
            PartName::Window,
            PartName::AgentList,
            PartName::TabBar,
            PartName::FindBar,
            PartName::Settings,
            PartName::FirstStart,
        ]
        .map(set_to),
        ["P-1", "C-4", "C-5", "C-6", "C-9", "C-14"]
    );
}

#[test]
fn a_function_that_is_not_defined_is_named_with_its_entry() {
    let faults = faults_with("components/C-3/function", r#""knob-of""#);

    assert_told(
        &faults,
        "C-3 (Button): the function `knob-of` is not defined",
    );
}

#[test]
fn a_function_that_two_entries_name_is_named_with_both() {
    let faults = faults_with("components/C-3/function", r#""mark-of""#);

    assert_told(
        &faults,
        "C-2 (Mark of a state) and C-3 (Button) have the function `mark-of`",
    );
}

#[test]
fn two_entries_with_their_functions_exchanged_are_both_named() {
    let faults = faults_after(|catalogue| {
        catalogue.set("components/C-2/function", r#""button-read-as""#);
        catalogue.set("components/C-3/function", r#""mark-of""#);
    });

    let of_the_marks = [
        "없음",
        "기다림",
        "오류",
        "완료",
        "쉬는 중",
        "작업 중",
        "꺼짐",
        "끝남",
    ]
    .map(|state| {
        format!("C-2 (Mark of a state): `상태의 표시/{state}` does not call `button-read-as`")
    });
    let of_the_buttons = ["새 탭", "고르기", "닫기"]
        .map(|state| format!("C-3 (Button): `단추/{state}` does not call `mark-of`"));
    let wanted: Vec<String> = of_the_marks.into_iter().chain(of_the_buttons).collect();
    assert_eq!(faults, wanted);
}

#[test]
fn a_default_part_of_a_function_that_no_entry_names_is_named_with_it() {
    let new_function = "(define (new-list view) (agent-list-of view))
(define-part :agent-list new-list)";
    let without_a_name = "(define-part :agent-list (lambda (view) (agent-list-of view)))";
    for (after, wanted) in [
        (
            new_function,
            "the part `:agent-list` is set to `new-list`, the function of no entry",
        ),
        (
            without_a_name,
            "the part `:agent-list` is set to a function without a name",
        ),
    ] {
        let shipped = shipped_with(("agent-list.scm", PART_OF_THE_LIST), after);

        assert_eq!(faults_with_the_default(&shipped), [wanted]);
    }
}

#[test]
fn a_default_configuration_that_does_not_load_is_a_fault() {
    let shipped = shipped_with(("agent-list.scm", PART_OF_THE_LIST), "(no-such-name)");
    let faults = faults_with_the_default(&shipped);

    assert_eq!(faults.len(), 1, "{faults:#?}");
    assert!(
        faults[0].starts_with("the default configuration does not load: agent-list.scm:"),
        "{faults:#?}"
    );
}
