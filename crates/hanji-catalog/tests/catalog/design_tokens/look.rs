#![cfg(test)]

use hanji_catalog::tokens::probe::Probe;
use hanji_configuration::shipped::Shipped;

use crate::world::{changed, shipped_with, shipped_with_more};

const SIZE_OF_THE_NAME: &str = ":size (get sizes :text-name)\n       :weight";
const PADDING_OF_THE_ROW: &str =
    ":height (get sizes :size-row)\n     :padding (get sizes :spacing-row)\n     ";
const COLOR_OF_THE_NAME: &str = ":color (get look :color-text-primary)\n       :name-of id";
const NODES_WITHOUT_A_TOKEN: &str = "(define-example \"시험/상자\" :width 100 :height 100
  (lambda (appearance)
    (column
     :grow 1 :width 50 :height 50 :padding 3 :gap 3 :radius 3
     :background \"#010203\" :hover-background \"#010203\"
     :pressed-background \"#010203\" :border \"#010203\"
     :border-top \"#010203\" :border-bottom \"#010203\"
     :border-left \"#010203\" :border-right \"#010203\"
     :focus-border \"#010203\")))
(define-example \"시험/글자\" :width 100 :height 100
  (lambda (appearance) (row (text \"말\"))))
(define-example \"시험/표시\" :width 100 :height 100
  (lambda (appearance) (row (turning-sign))))";
const LOOK_OF_A_BOX: [&str; 14] = [
    ":background",
    ":hover-background",
    ":pressed-background",
    ":border",
    ":border-top",
    ":border-bottom",
    ":border-left",
    ":border-right",
    ":focus-border",
    ":width",
    ":height",
    ":padding",
    ":gap",
    ":radius",
];
const LOOK_OF_A_TEXT: [&str; 2] = [":color", ":size"];

fn faults(shipped: &Shipped) -> Vec<String> {
    let faults = Probe::of(shipped).unwrap().faults().into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

fn from_no_token(example: &str, properties: &[&str]) -> Vec<String> {
    let told = |appearance: &str| -> Vec<String> {
        let properties = properties.iter();
        properties
            .map(|property| {
                format!(
                    "a node of `{example}` takes its `{property}` from no token in the \
                     {appearance} appearance"
                )
            })
            .collect()
    };
    [told("light"), told("dark")].concat()
}

#[test]
fn a_value_of_a_row_that_no_token_gives_is_named_with_an_example_and_the_property() {
    let with_a_gap_of_its_own = changed(
        shipped_with_more("tabs.scm", "(define row-gap 6)"),
        (
            "components.scm",
            &format!("{PADDING_OF_THE_ROW}:gap (get sizes :spacing-in-row)\n     :radius"),
        ),
        &format!("{PADDING_OF_THE_ROW}:gap row-gap\n     :radius"),
    );
    for (shipped, property) in [
        (with_a_gap_of_its_own, ":gap"),
        (
            shipped_with(("components.scm", SIZE_OF_THE_NAME), ":weight"),
            ":size",
        ),
        (
            shipped_with(("components.scm", COLOR_OF_THE_NAME), ":name-of id"),
            ":color",
        ),
    ] {
        let faults = faults(&shipped);

        for fault in from_no_token("목록의 줄/상태 없음", &[property]) {
            assert!(faults.contains(&fault), "`{fault}` in {faults:#?}");
        }
    }
}

#[test]
fn each_value_of_the_look_is_asked_of_a_token_and_the_share_of_the_room_is_not() {
    let shipped = shipped_with_more("examples.scm", NODES_WITHOUT_A_TOKEN);

    let faults = faults(&shipped);

    let wanted = [
        from_no_token("시험/상자", &LOOK_OF_A_BOX),
        from_no_token("시험/글자", &LOOK_OF_A_TEXT),
        from_no_token("시험/표시", &LOOK_OF_A_TEXT),
    ];
    assert_eq!(faults, wanted.concat());
}
