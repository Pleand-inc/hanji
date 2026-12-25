#![cfg(test)]

use crate::json::Json;
use crate::world::{assert_told, faults_after, faults_with};

fn add_a_proposed_component(catalogue: &mut Json) {
    let mut added = catalogue.at("components/C-3").clone();
    let mut set = |key: &str, value: &str| {
        added.entries().insert(key.to_owned(), Json::read(value));
    };
    set("number", r#""C-6""#);
    set("name", r#""Field""#);
    set("koreanName", r#""입력 칸""#);
    set("standing", r#""proposed""#);
    set("function", "null");
    set("examples", "[]");
    added.at("structure/tokens").items().clear();
    catalogue.at("components").items().push(added);
}

fn faults_beside_a_proposed_component(path: &str, value: &str) -> Vec<String> {
    faults_after(|catalogue| {
        add_a_proposed_component(catalogue);
        catalogue.set(path, value);
    })
}

#[test]
fn a_standing_that_is_not_allowed_names_the_entry() {
    let done = faults_with("components/C-3/standing", r#""done""#);
    let without_a_function = faults_with("components/C-3/function", "null");
    let without_an_example = faults_with("components/C-3/examples", "[]");

    assert_eq!(done, ["C-3 (Button): the value of `standing` does not fit"]);
    assert_eq!(
        without_a_function,
        ["C-3 (Button): it is ready and has no function"]
    );
    assert_told(
        &without_an_example,
        "C-3 (Button): it is ready and has no example",
    );
}

#[test]
fn a_proposed_component_without_code_has_no_fault() {
    let faults = faults_after(add_a_proposed_component);

    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn a_proposed_component_with_code_is_named() {
    for (key, value, code) in [
        ("function", r#""field-of""#, "function"),
        ("examples", r#"["빈 칸"]"#, "example"),
        ("structure/tokens", r#"["T-size-row"]"#, "token"),
    ] {
        let faults = faults_beside_a_proposed_component(&format!("components/C-6/{key}"), value);

        assert_told(
            &faults,
            &format!("C-6 (Field): it is proposed and names its {code}"),
        );
    }
}

#[test]
fn a_ready_entry_that_is_made_of_a_proposed_one_names_both() {
    let in_a_slot = faults_beside_a_proposed_component(
        "components/C-4/structure/slots/foot/holds",
        r#"["C-6"]"#,
    );
    let in_a_step = faults_beside_a_proposed_component("scenarios/S-2/steps/0/target", r#""C-6""#);

    assert_eq!(
        in_a_slot,
        [
            "C-4 (Agent list): `structure.slots[1].holds` names C-6, which is proposed, while the \
          entry is ready"
        ]
    );
    assert_eq!(
        in_a_step,
        [
            "S-2 (Open a tab): `steps[0].target` names C-6, which is proposed, while the entry is \
          ready"
        ]
    );
}

#[test]
fn a_proposed_entry_may_be_made_of_a_proposed_one() {
    let slot = r#"[{ "name": "inside", "holds": ["C-6"], "allows": ["R-5"] }]"#;
    let faults = faults_after(|catalogue| {
        add_a_proposed_component(catalogue);
        let mut second = catalogue.at("components/C-6").clone();
        let names = second.entries();
        names.insert("number".to_owned(), Json::read(r#""C-7""#));
        names.insert("koreanName".to_owned(), Json::read(r#""찾기""#));
        second.set("structure/slots", slot);
        catalogue.at("components").items().push(second);
    });

    assert_eq!(faults, Vec::<String>::new());
}
