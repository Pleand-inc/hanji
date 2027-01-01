#![cfg(test)]

use hanji_catalog::tokens::outside::faults_of;
use hanji_configuration::shipped::Shipped;

use crate::world::{shipped, shipped_with, shipped_with_more, text_of};

const PADDING_OF_THE_ROW: &str = ":height (get sizes :size-row)\n     :padding (get sizes :spacing-row)\n     \
     :gap (get sizes :spacing-in-row)\n     :radius";
const COLOR_OF_THE_NAME: &str = ":color (get look :color-text-primary)\n       :name-of id";
const FILES_THAT_BUILD_NODES: [&str; 7] = [
    "components.scm",
    "agent-list.scm",
    "tab-bar.scm",
    "find-bar.scm",
    "settings-part.scm",
    "first-start.scm",
    "window.scm",
];

fn faults(shipped: &Shipped) -> Vec<String> {
    let faults = faults_of(shipped).unwrap().into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

fn line_of(shipped: &Shipped, (file, text): (&str, &str)) -> usize {
    let whole = text_of(shipped, file);
    let (before, _) = whole.split_once(text).unwrap();
    before.matches('\n').count() + 1
}

fn assert_one_fault(shipped: &Shipped, (file, text): (&str, &str), stray: &str) {
    let faults = faults(shipped);
    let line = line_of(shipped, (file, text));
    assert_eq!(faults.len(), 1, "{faults:#?}");
    assert!(
        faults[0].starts_with(&format!("{file}:{line}:")),
        "line {line}: {faults:#?}"
    );
    assert!(
        faults[0].ends_with(&format!(": {stray} stands outside `tokens.scm`")),
        "{faults:#?}"
    );
}

#[test]
fn the_committed_files_hold_no_value_of_their_own() {
    let shipped = shipped();

    assert_eq!(faults(&shipped), Vec::<String>::new());
    assert!(text_of(&shipped, "options.scm").contains("\"#ffffff\""));
    assert!(text_of(&shipped, "window.scm").contains(":grow 1"));
}

#[test]
fn a_written_value_in_a_file_that_builds_nodes_is_named_with_its_line() {
    for ((file, before), (after, written), stray) in [
        (
            ("components.scm", PADDING_OF_THE_ROW),
            (
                ":height (get sizes :size-row)\n     :padding 6\n     \
                 :gap (get sizes :spacing-in-row)\n     :radius",
                ":padding 6",
            ),
            "a number",
        ),
        (
            ("components.scm", COLOR_OF_THE_NAME),
            (
                ":color \"#1d1d1f\"\n       :name-of id",
                ":color \"#1d1d1f\"",
            ),
            "the colour `#1d1d1f`",
        ),
        (
            (
                "window.scm",
                "(apply percent (cdr (get sizes :size-drawer)))",
            ),
            ("(percent 40)", "(percent 40)"),
            "a number",
        ),
        (
            (
                "window.scm",
                "(apply percent (cdr (get sizes :size-drawer)))",
            ),
            ("(percent 40.5)", "(percent 40.5)"),
            "a number",
        ),
        (
            ("tab-bar.scm", ":gap (get sizes :spacing-bar)"),
            (":gap 4", ":gap 4"),
            "a number",
        ),
    ] {
        let shipped = shipped_with((file, before), after);

        assert_one_fault(&shipped, (file, written), stray);
    }
}

#[test]
fn each_file_that_builds_nodes_is_read() {
    for file in FILES_THAT_BUILD_NODES {
        let shipped = shipped_with_more(file, "(define extra 5)");

        assert_one_fault(&shipped, (file, "(define extra"), "a number");
    }
}

#[test]
fn each_function_of_arithmetic_is_named_with_its_line() {
    for function in [
        "+",
        "-",
        "*",
        "/",
        "quotient",
        "remainder",
        "modulo",
        "abs",
        "min",
        "max",
        "floor",
        "ceiling",
        "round",
        "truncate",
    ] {
        let computed = format!("({function} (get sizes :spacing-row) (get sizes :spacing-in-row))");
        let gap_of_the_rows = ("agent-list.scm", "(get sizes :spacing-rows)");
        let shipped = shipped_with(gap_of_the_rows, &computed);

        let stray = format!("the arithmetic of `{function}`");
        assert_one_fault(&shipped, ("agent-list.scm", &computed), &stray);
    }
}

#[test]
fn a_number_may_be_a_value_of_grow_and_of_no_other_property() {
    let of_grow = shipped_with_more("window.scm", "(define (extra) (column :grow 1))");
    let of_the_gap = shipped_with_more("window.scm", "(define (extra) (column :gap 1))");

    assert_eq!(faults(&of_grow), Vec::<String>::new());
    assert_one_fault(&of_the_gap, ("window.scm", "(define (extra)"), "a number");
}

#[test]
fn a_color_in_a_file_beside_the_options_is_named_with_its_line() {
    for color in ["#ffffff", "#FFFFFF80"] {
        let form = format!("(define extra \"{color}\")");
        let shipped = shipped_with_more("tabs.scm", &form);

        let stray = format!("the colour `{color}`");
        assert_one_fault(&shipped, ("tabs.scm", "(define extra"), &stray);
    }
}

#[test]
fn a_number_of_the_examples_is_a_side_of_an_example_or_stands_in_a_view() {
    let example_of = |node: &str| {
        format!("(define-example \"줄\"\n :width 60\n :height 40\n (lambda (appearance)\n {node}))")
    };
    let call_with_a_padding = "(button-of \"새 탭\" 'new-tab (look-in appearance) :padding 4)";
    for (added, written, stray) in [
        (
            example_of(call_with_a_padding),
            call_with_a_padding,
            "a number",
        ),
        (example_of("(row :width 4)"), "(row :width 4)", "a number"),
        (
            "(define extra 4)".to_owned(),
            "(define extra 4)",
            "a number",
        ),
        (
            example_of("(row :background \"#ffffff\")"),
            "(row :background \"#ffffff\")",
            "the colour `#ffffff`",
        ),
    ] {
        let shipped = shipped_with_more("examples.scm", &added);

        assert_one_fault(&shipped, ("examples.scm", written), stray);
    }
}
