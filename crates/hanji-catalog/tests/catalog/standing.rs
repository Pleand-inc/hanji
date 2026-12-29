#![cfg(test)]

use crate::json::Json;
use crate::world::{assert_told, faults_after, faults_with};

fn add_a_proposed_entry(catalogue: &mut Json, like: (&str, &str), written: [&str; 3]) {
    let (list, of) = like;
    let mut added = catalogue.at(&format!("{list}/{of}")).clone();
    let keys = ["number", "name", "koreanName", "standing"];
    for (key, text) in keys
        .into_iter()
        .zip(written.into_iter().chain(["proposed"]))
    {
        let text = Json::Text(text.to_owned());
        added.entries().insert(key.to_owned(), text);
    }
    catalogue.at(list).items().push(added);
}

fn take_out_the_code(catalogue: &mut Json, path: &str) {
    catalogue.set(&format!("{path}/function"), "null");
    catalogue.set(&format!("{path}/examples"), "[]");
    catalogue.set(&format!("{path}/structure/tokens"), "[]");
}

fn add_a_proposed_component(catalogue: &mut Json) {
    let written = ["C-10", "Field", "입력 칸"];
    add_a_proposed_entry(catalogue, ("components", "C-3"), written);
    take_out_the_code(catalogue, "components/C-10");
}

fn add_a_proposed_pattern(catalogue: &mut Json) {
    let written = ["P-2", "Side by side", "나란한 창"];
    add_a_proposed_entry(catalogue, ("patterns", "P-1"), written);
    take_out_the_code(catalogue, "patterns/P-2");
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
fn a_ready_pattern_without_its_function_or_its_example_is_named() {
    let without_a_function = faults_with("patterns/P-1/function", "null");
    let without_an_example = faults_with("patterns/P-1/examples", "[]");

    assert_told(
        &without_a_function,
        "P-1 (Window frame): it is ready and has no function",
    );
    assert_told(
        &without_an_example,
        "P-1 (Window frame): it is ready and has no example",
    );
}

#[test]
fn a_proposed_component_and_a_proposed_pattern_without_code_have_no_fault() {
    let with_a_component = faults_after(add_a_proposed_component);
    let with_a_pattern = faults_after(add_a_proposed_pattern);

    assert_eq!(with_a_component, Vec::<String>::new());
    assert_eq!(with_a_pattern, Vec::<String>::new());
}

#[test]
fn a_proposed_component_and_a_proposed_pattern_with_code_are_named() {
    for (key, value, code) in [
        ("function", r#""field-of""#, "function"),
        ("examples", r#"["빈 칸"]"#, "example"),
        ("structure/tokens", r#"["T-size-row"]"#, "token"),
    ] {
        let of_the_component =
            faults_beside_a_proposed_component(&format!("components/C-10/{key}"), value);
        let of_the_pattern = faults_after(|catalogue| {
            add_a_proposed_pattern(catalogue);
            catalogue.set(&format!("patterns/P-2/{key}"), value);
        });

        assert_told(
            &of_the_component,
            &format!("C-10 (Field): it is proposed and names its {code}"),
        );
        assert_told(
            &of_the_pattern,
            &format!("P-2 (Side by side): it is proposed and names its {code}"),
        );
    }
}

#[test]
fn a_ready_entry_that_is_made_of_a_proposed_one_names_both() {
    let in_a_slot = faults_beside_a_proposed_component(
        "components/C-4/structure/slots/foot/holds",
        r#"["C-10"]"#,
    );
    let in_a_step = faults_beside_a_proposed_component("scenarios/S-2/steps/0/target", r#""C-10""#);

    assert_eq!(
        in_a_slot,
        [
            "C-4 (Agent list): `structure.slots[1].holds` names C-10, which is proposed, while the \
          entry is ready"
        ]
    );
    assert_eq!(
        in_a_step,
        [
            "S-2 (Open a tab): `steps[0].target` names C-10, which is proposed, while the entry is \
          ready"
        ]
    );
}

#[test]
fn each_other_field_of_a_ready_entry_that_names_a_proposed_one_names_both() {
    for (path, value, told) in [
        (
            "services/G-1/screens",
            r#"["V-2"]"#,
            "G-1 (hanji): `screens` names V-2",
        ),
        (
            "screens/V-1/patterns",
            r#"["P-2"]"#,
            "V-1 (Window): `patterns` names P-2",
        ),
        (
            "scenarios/S-1/patterns",
            r#"["P-2"]"#,
            "S-1 (Show another tab): `patterns` names P-2",
        ),
        (
            "joiningRules/J-1/joins",
            r#"["C-10"]"#,
            "J-1 (Slot and meaning): `joins` names C-10",
        ),
        (
            "scenarios/S-1/steps/0/input",
            r#""R-16""#,
            "S-1 (Show another tab): `steps[0].input` names R-16",
        ),
        (
            "components/C-3/behavior/takes",
            r#"["R-16"]"#,
            "C-3 (Button): `behavior.takes` names R-16",
        ),
        (
            "components/C-4/structure/slots/rows/allows",
            r#"["R-16"]"#,
            "C-4 (Agent list): `structure.slots[0].allows` names R-16",
        ),
    ] {
        let faults = faults_after(|catalogue| {
            let screen = ["V-2", "Small window", "작은 창"];
            let meaning = ["R-16", "Draw", "그리기"];
            add_a_proposed_component(catalogue);
            add_a_proposed_pattern(catalogue);
            add_a_proposed_entry(catalogue, ("screens", "V-1"), screen);
            add_a_proposed_entry(catalogue, ("sharedRules", "R-5"), meaning);
            catalogue.set(path, value);
        });

        let wanted = format!("{told}, which is proposed, while the entry is ready");
        assert_told(&faults, &wanted);
    }
}

#[test]
fn a_proposed_entry_may_be_made_of_a_proposed_one() {
    let slot = r#"[{ "name": "inside", "holds": ["C-10"], "allows": ["R-5"] }]"#;
    let faults = faults_after(|catalogue| {
        add_a_proposed_component(catalogue);
        let written = ["C-11", "Search", "검색"];
        add_a_proposed_entry(catalogue, ("components", "C-10"), written);
        catalogue.set("components/C-11/structure/slots", slot);
    });

    assert_eq!(faults, Vec::<String>::new());
}
