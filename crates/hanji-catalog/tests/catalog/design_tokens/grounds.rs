#![cfg(test)]

use hanji_app::configuration::shipped::Shipped;
use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::tokens::grounds::faults_of;

use crate::world::{catalogue_after, committed, shipped, shipped_with_more};

const PANEL_ALONE: &str = r#"["color-background-panel"]"#;
const PANEL_AND_SHOWN: &str = r#"["color-background-panel", "color-background-shown"]"#;
const SHOWN_AND_HOVER: &str = r#"["color-background-shown", "color-background-hover"]"#;
const SHOWN_ROW_THAT_IS_DONE: &str = "(define-example \"목록의 줄/보이는 완료\"
  :width 224 :height 46
  (lambda (appearance)
    (row-of (tab-with-status :done) #t (look-in appearance))))";

fn catalogue_with(token: &str, stands_on: &str) -> Catalogue {
    catalogue_after(|catalogue| catalogue.set(&format!("tokens/{token}/standsOn"), stands_on))
}

fn faults(catalogue: &Catalogue, shipped: &Shipped) -> Vec<String> {
    let faults = faults_of(catalogue, shipped).unwrap().into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

fn shipped_with_the_node(node: &str) -> Shipped {
    let example = format!(
        "(define-example \"시험\" :width 100 :height 100
           (lambda (appearance) (let ((look (look-in appearance))) {node})))"
    );
    shipped_with_more("examples.scm", &example)
}

fn in_both_appearances(token: &str, background: &str, example: &str) -> [String; 2] {
    ["light", "dark"].map(|appearance| {
        format!(
            "`{token}` stands on {background} in `{example}` in the {appearance} appearance, \
             and does not name it"
        )
    })
}

#[test]
fn each_text_of_each_committed_example_stands_on_a_background_that_its_color_names() {
    assert_eq!(faults(&committed(), &shipped()), Vec::<String>::new());
}

#[test]
fn a_color_of_text_that_names_nothing_is_named() {
    let faults = faults(&catalogue_with("color-text-quiet", "[]"), &shipped());

    assert_eq!(faults[0], "`color-text-quiet` names no background");
}

#[test]
fn a_color_of_text_that_names_something_else_is_named_with_it() {
    for other in ["color-border-edge", "color-background-knob"] {
        let named = format!(
            r#"["color-background-panel", "color-background-shown",
                "color-background-hover", "{other}"]"#
        );

        let faults = faults(&catalogue_with("color-text-quiet", &named), &shipped());

        assert_eq!(
            faults,
            [format!(
                "`color-text-quiet` stands on `{other}`, which is no background"
            )]
        );
    }
}

#[test]
fn a_text_on_a_background_that_its_color_does_not_name_is_named_with_the_example() {
    let catalogue = catalogue_with("color-text-done", PANEL_ALONE);
    let shipped = shipped_with_more("examples.scm", SHOWN_ROW_THAT_IS_DONE);

    let faults = faults(&catalogue, &shipped);

    let wanted = in_both_appearances(
        "color-text-done",
        "`color-background-shown`",
        "목록의 줄/보이는 완료",
    );
    for fault in wanted {
        assert!(faults.contains(&fault), "{faults:#?}");
    }
}

#[test]
fn a_text_on_a_background_under_the_pointer_that_its_color_does_not_name_is_named() {
    let catalogue = catalogue_with("color-text-done", PANEL_AND_SHOWN);

    let faults = faults(&catalogue, &shipped());

    let wanted = in_both_appearances(
        "color-text-done",
        "`color-background-hover`",
        "목록의 줄/완료",
    );
    for fault in wanted {
        assert!(faults.contains(&fault), "{faults:#?}");
    }
}

#[test]
fn a_text_without_a_background_around_it_stands_on_the_panel() {
    let catalogue = catalogue_with("color-text-error", SHOWN_AND_HOVER);
    let shipped = shipped_with_the_node("(text :color (get look :color-text-error) \"말\")");

    let faults = faults(&catalogue, &shipped);

    for fault in in_both_appearances("color-text-error", "`color-background-panel`", "시험") {
        assert!(faults.contains(&fault), "{faults:#?}");
    }
}

#[test]
fn a_text_stands_on_the_nearest_background_and_on_each_one_under_the_pointer() {
    let shipped = shipped_with_the_node(
        "(column
           :background (get look :color-border-edge)
           :hover-background (get look :color-text-done)
           (row
             :background (get look :color-background-panel)
             :hover-background \"#010101\"
             (text :color (get look :color-text-quiet) \"말\")))",
    );

    let faults = faults(&committed(), &shipped);

    let under_the_pointer = ["`color-text-done`", "the colour of no token"];
    let [done, of_no_token] = under_the_pointer
        .map(|background| in_both_appearances("color-text-quiet", background, "시험"));
    let wanted: Vec<String> = (0..2)
        .flat_map(|place| [done[place].clone(), of_no_token[place].clone()])
        .collect();
    assert_eq!(faults, wanted);
}

#[test]
fn a_turning_sign_stands_on_a_background_as_a_text_does() {
    let shipped = shipped_with_the_node(
        "(row
           :background (get look :color-border-edge)
           (turning-sign :color (get look :color-text-quiet)))",
    );

    let faults = faults(&committed(), &shipped);

    assert_eq!(
        faults,
        in_both_appearances("color-text-quiet", "`color-border-edge`", "시험")
    );
}
