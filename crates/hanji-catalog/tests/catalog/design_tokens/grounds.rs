#![cfg(test)]

use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::examples::{Built, BuiltExamples};
use hanji_catalog::tokens::grounds::faults_of;
use hanji_catalog::tokens::written::WrittenTokens;
use hanji_configuration::layout::Scrolls;
use hanji_configuration::shipped::Shipped;

use crate::world::{catalogue_after, committed, shipped, shipped_with_more};

const PANEL_ALONE: &str = r#"["color-background-panel"]"#;
const PANEL_AND_SHOWN: &str = r#"["color-background-panel", "color-background-shown"]"#;
const SHOWN_ALONE: &str = r#"["color-background-shown"]"#;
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
fn a_raised_background_stands_around_each_example_of_what_stands_in_a_group() {
    let shipped = shipped();
    let written = WrittenTokens::of(&shipped).unwrap();
    let examples = BuiltExamples::of(&shipped).unwrap();

    for component in [
        "설정의 줄/",
        "여는 줄/",
        "스위치/",
        "크기 조절/",
        "고르는 칸/",
    ] {
        let of_the_component = examples.all.iter();
        let of_the_component: Vec<&Built> = of_the_component
            .filter(|built| built.name.starts_with(component))
            .collect();
        assert_ne!(of_the_component.len(), 0, "{component}");
        for built in of_the_component {
            let layout = built.plan.layout(&Scrolls::default());
            let outermost = built.plan.node(layout.placed[0].node).unwrap();
            let raised = written.color("color-background-raised", built.appearance);
            assert_eq!(outermost.style.background, raised, "{}", built.name);
        }
    }
}

#[test]
fn a_color_of_text_that_names_nothing_is_named() {
    let faults = faults(&catalogue_with("color-text-quiet", "[]"), &shipped());

    assert_eq!(faults[0], "`color-text-quiet` names no background");
}

#[test]
fn a_color_of_text_that_names_something_else_is_named_with_it() {
    for other in ["color-border-edge", "color-background-edge"] {
        let named = format!(
            r#"["color-background-panel", "color-background-raised",
                "color-background-shown", "color-background-hover",
                "color-background-page", "{other}"]"#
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
fn a_text_on_a_background_of_a_press_that_its_color_does_not_name_is_named() {
    let panel_and_hover = r#"["color-background-panel", "color-background-hover"]"#;
    let catalogue = catalogue_with("color-text-done", panel_and_hover);

    let faults = faults(&catalogue, &shipped());

    let wanted = in_both_appearances(
        "color-text-done",
        "`color-background-shown`",
        "목록의 줄/완료",
    );
    for fault in wanted {
        assert!(faults.contains(&fault), "{faults:#?}");
    }
}

#[test]
fn a_text_without_a_background_around_it_stands_on_the_panel() {
    let catalogue = catalogue_with("color-text-done", SHOWN_ALONE);
    let shipped = shipped_with_the_node("(row (text :color (get look :color-text-done) \"완료\"))");

    let faults = faults(&catalogue, &shipped);

    for fault in in_both_appearances("color-text-done", "`color-background-panel`", "시험") {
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
