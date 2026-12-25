#![cfg(test)]

use crate::world::{assert_told, faults_with};

#[test]
fn a_name_that_is_not_so_is_named_with_its_entry() {
    for (key, name, wanted) in [
        ("name", "단추", "C-3 (단추): `단추` is no English name"),
        ("name", "ㄱ", "C-3 (ㄱ): `ㄱ` is no English name"),
        ("name", "", "C-3 (): `` is no English name"),
        (
            "koreanName",
            "Button",
            "C-3 (Button): `Button` is no Korean name",
        ),
        ("koreanName", "ㄱ", "C-3 (Button): `ㄱ` is no Korean name"),
    ] {
        let faults = faults_with(&format!("components/C-3/{key}"), &format!("\"{name}\""));

        assert_eq!(faults, [wanted]);
    }
}

#[test]
fn two_entries_with_one_korean_name_are_named_with_it() {
    let two_components = faults_with("components/C-2/koreanName", r#""단추""#);
    let a_pattern_and_a_component = faults_with("components/C-4/koreanName", r#""창""#);

    assert_told(
        &two_components,
        "C-2 (Mark of a state) and C-3 (Button) have the Korean name `단추`",
    );
    assert_told(
        &a_pattern_and_a_component,
        "P-1 (Window frame) and C-4 (Agent list) have the Korean name `창`",
    );
}
