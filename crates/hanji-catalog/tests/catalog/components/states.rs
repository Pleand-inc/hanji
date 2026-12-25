#![cfg(test)]

use hanji_app::configuration::shipped::Shipped;
use hanji_app::pipe::told::Appearance;
use hanji_catalog::components::fault::ComponentFault;
use hanji_catalog::components::states::faults_of;
use hanji_catalog::examples::BuiltExamples;

use crate::world::{committed, shipped, shipped_with};

const WEIGHT_OF_THE_NAME: &str = ":weight (name-weight shown)";

fn faults(shipped: &Shipped) -> Vec<ComponentFault> {
    faults_of(&committed(), &BuiltExamples::of(shipped).unwrap())
}

fn told_by_colors(examples: [&str; 2], appearance: Appearance) -> ComponentFault {
    ComponentFault::ToldByColorsAlone {
        examples: examples.map(str::to_owned),
        appearance,
    }
}

fn in_both_appearances(examples: [&str; 2]) -> [ComponentFault; 2] {
    [Appearance::Light, Appearance::Dark].map(|appearance| told_by_colors(examples, appearance))
}

#[test]
fn each_two_committed_examples_of_an_entry_differ_in_more_than_colors() {
    assert_eq!(faults(&shipped()), []);
}

#[test]
fn a_shown_row_that_differs_in_its_background_alone_is_named() {
    let shipped = shipped_with(("components.scm", WEIGHT_OF_THE_NAME), ":weight :regular");

    assert_eq!(
        faults(&shipped),
        in_both_appearances(["목록의 줄/상태 없음", "목록의 줄/보이는 탭"])
    );
}

#[test]
fn two_marks_of_one_sign_in_two_colors_are_named() {
    let shipped = shipped_with(("components.scm", ":done \"✓\""), ":done \"✕\"");

    assert_eq!(
        faults(&shipped),
        in_both_appearances(["상태의 표시/오류", "상태의 표시/완료"])
    );
}

#[test]
fn a_state_that_differs_in_nothing_is_named() {
    let idle = "(mark-of :idle \"쉬는 중\" look)";
    let shipped = shipped_with(("examples.scm", idle), "(mark-of :unreported \"\" look)");

    assert_eq!(
        faults(&shipped),
        in_both_appearances(["상태의 표시/없음", "상태의 표시/쉬는 중"])
    );
}

#[test]
fn a_state_that_is_told_by_colors_in_one_appearance_alone_is_named_with_it() {
    let regular_in_the_dark = ":weight (if (eq? look dark-colors) :regular (name-weight shown))";
    let shipped = shipped_with(("components.scm", WEIGHT_OF_THE_NAME), regular_in_the_dark);

    let examples = ["목록의 줄/상태 없음", "목록의 줄/보이는 탭"];
    assert_eq!(
        faults(&shipped),
        [told_by_colors(examples, Appearance::Dark)]
    );
}
