#![cfg(test)]

use crate::world::{assert_told, faults_after, faults_with};

#[test]
fn a_rule_that_is_not_so_is_named() {
    let another = faults_with("sharedRules/R-7/about", r#""colour""#);
    let without = faults_after(|catalogue| catalogue.take_out("sharedRules/R-7/criterion"));
    let misplaced = faults_with("sharedRules/R-4/criterion", r#""1.4.3""#);

    assert_told(
        &another,
        "R-7 (Contrast of text): the value of `about` does not fit",
    );
    assert_eq!(
        without,
        ["R-7 (Contrast of text): the key `criterion` is missing"]
    );
    assert_eq!(misplaced, ["R-4 (View): it holds no key `criterion`"]);
}

#[test]
fn a_criterion_that_wcag_does_not_have_is_named_with_its_rule() {
    for criterion in ["9.9.9", "1.4.14", "4.1.1", "1.4", ""] {
        let faults = faults_with("sharedRules/R-7/criterion", &format!("\"{criterion}\""));

        assert_eq!(
            faults,
            [format!(
                "R-7 (Contrast of text): WCAG 2.2 has no criterion `{criterion}`"
            )]
        );
    }
}

#[test]
fn the_last_criterion_of_each_guideline_is_taken() {
    for criterion in [
        "1.1.1", "1.2.9", "1.3.6", "1.4.13", "2.1.4", "2.2.6", "2.3.3", "2.4.13", "2.5.8", "3.1.6",
        "3.2.6", "3.3.9", "4.1.3",
    ] {
        let faults = faults_with("sharedRules/R-7/criterion", &format!("\"{criterion}\""));

        assert_eq!(faults, Vec::<String>::new(), "{criterion}");
    }
}
