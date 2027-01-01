#![cfg(test)]

use hanji_configuration::names::PartName;
use hanji_configuration::tree::{NodeKind, PlaceName};
use hanji_lisp::{Failure, Kind};

use crate::world::{
    DEFAULT, TREES_WITH_A_MISPLACED_DRAWER, World, failure_of, failures_with, fault_of, part_with,
    read, tab, texts_of, tree_of, view_of, window_with, with_an_open_drawer,
};

fn assert_stands_at_the_call(failure: &Failure) {
    assert_eq!(
        (failure.place.line, failure.place.column),
        (2, 1),
        "{failure}"
    );
}

#[test]
fn the_user_writes_the_agent_list_alone() {
    let world = World::with(&part_with("(text \"mine\")"));

    assert_eq!(world.list(), ["mine"]);
    assert_eq!(world.texts(PartName::TabBar), ["default bar"]);
    assert_eq!(world.runtime.trees().window.count_of(PlaceName::TabBar), 1);
}

#[test]
fn a_tab_bar_of_the_user_reads_the_view() {
    let user = format!(
        "(define-part :tab-bar (lambda (view) (text (get (car (get view :tabs)) :name)))) {}",
        window_with("(column (tab-bar :height 30) (agent-terminal :grow 1))")
    );
    let world = World::seeing(&user, view_of(vec![tab(1, "결제")]));

    assert_eq!(world.texts(PartName::TabBar), ["결제"]);
}

#[test]
fn a_tab_bar_without_a_place_is_neither_shown_nor_built() {
    let mut world = World::with(&format!(
        "(define-part :tab-bar (lambda (view) (begin (log-message \"built\") (row)))) {}",
        window_with("(column (agent-terminal :grow 1))")
    ));
    world.forget();

    world.change_the_view(|view| view.tabs.truncate(1));

    assert!(!world.runtime.trees().is_shown(PartName::TabBar));
    assert_eq!(world.count_in_the_log("built"), 0);
}

#[test]
fn an_agent_list_without_a_place_is_neither_shown_nor_built() {
    let mut world = World::with(&format!(
        "{} {}",
        part_with("(begin (log-message \"built\") (row))"),
        window_with("(column (agent-terminal :grow 1))")
    ));
    world.forget();

    world.change_the_view(|view| "review".clone_into(&mut view.tabs[0].tab.name));

    assert!(!world.runtime.trees().is_shown(PartName::AgentList));
    assert_eq!(world.count_in_the_log("built"), 0);
}

#[test]
fn a_part_that_returns_a_string_fails() {
    let failure = fault_of("\"claude\"");

    assert_eq!(failure.kind, Kind::Type);
    assert!(failure.expected.contains("a node"), "{failure}");
}

#[test]
fn a_part_of_another_name_fails_at_the_name() {
    let failure = failure_of("(define-part :status-bar (lambda (view) (row)))");

    assert_eq!(failure.kind, Kind::Value);
    assert_eq!((failure.place.line, failure.place.column), (1, 14));
}

#[test]
fn a_line_end_in_a_text_is_drawn_as_a_space() {
    assert_eq!(texts_of(&tree_of("(text \"a\\nb\")")), ["a b"]);
}

#[test]
fn a_property_after_the_string_fails() {
    let failure = fault_of("(row :gap 8 (text \"claude\" :weight :bold))");

    assert_eq!(failure.kind, Kind::Arguments);
    assert!(failure.message.contains("stand before"), "{failure}");
}

#[test]
fn a_property_after_a_child_fails() {
    for kind in ["row", "column", "scroll"] {
        let failure = fault_of(&format!("({kind} (text \"a\") :gap 8)"));

        assert_eq!(failure.kind, Kind::Arguments, "{kind}");
        assert!(failure.message.contains("stand before"), "{failure}");
    }
}

#[test]
fn a_property_without_a_value_fails() {
    let failure = fault_of("(row :gap)");

    assert_eq!(failure.kind, Kind::Arguments);
    assert!(failure.message.contains("`:gap` has no value"), "{failure}");
}

#[test]
fn a_property_that_the_node_does_not_have_fails_with_those_that_it_has() {
    for (call, property, others) in [
        (
            "(row :colour \"#ffffff\")",
            ":colour",
            [":gap", ":on-click"],
        ),
        ("(scroll :radius 4)", ":radius", [":gap", ":align"]),
        (
            "(scroll :on-click '(new-tab))",
            ":on-click",
            [":gap", ":align"],
        ),
        ("(scroll :moves-tab 3)", ":moves-tab", [":gap", ":align"]),
        (
            "(scroll :hover-background \"#ffffff\")",
            ":hover-background",
            [":gap", ":align"],
        ),
        (
            "(scroll :pressed-background \"#ffffff\")",
            ":pressed-background",
            [":gap", ":align"],
        ),
        (
            "(turning-sign :hover-background \"#ffffff\")",
            ":hover-background",
            [":color", ":size"],
        ),
        (
            "(turning-sign :pressed-background \"#ffffff\")",
            ":pressed-background",
            [":color", ":size"],
        ),
        ("(row :find-field #t)", ":find-field", [":gap", ":radius"]),
        ("(row :color \"#ffffff\")", ":color", [":gap", ":radius"]),
        (
            "(text :focus-border \"#ffffff\" \"a\")",
            ":focus-border",
            [":color", ":size"],
        ),
        (
            "(turning-sign :focus-border \"#ffffff\")",
            ":focus-border",
            [":color", ":size"],
        ),
        (
            "(row :text-align :center)",
            ":text-align",
            [":gap", ":radius"],
        ),
        (
            "(text :text-aline :center \"a\")",
            ":text-aline",
            [":text-align", ":weight"],
        ),
        (
            "(turning-sign :weight :bold)",
            ":weight",
            [":color", ":size"],
        ),
    ] {
        let failure = fault_of(&format!("\n{call}"));

        assert_stands_at_the_call(&failure);
        assert!(
            failure.message.contains(&format!("`{property}`")),
            "{failure}"
        );
        for other in others {
            assert!(failure.message.contains(other), "{failure}");
        }
    }
}

#[test]
fn a_place_of_the_app_takes_no_colour_for_the_line_around_what_is_pressed() {
    for (part, place) in [
        (":window (lambda (view)", "tab-bar"),
        (":window (lambda (view)", "agent-list"),
        (":window (lambda (view)", "agent-terminal"),
        (":window (lambda (view)", "drawer"),
        (":settings (lambda (view options)", "terminal-sample"),
    ] {
        let failure = failure_of(&format!(
            "(define-part {part}\n({place} :focus-border \"#ffffff\")))"
        ));
        assert_stands_at_the_call(&failure);
        assert!(failure.message.contains("`:focus-border`"), "{failure}");
    }
}

#[test]
fn a_size_out_of_the_range_fails_with_the_range() {
    let failure = fault_of("\n(text :size 200 \"claude\")");

    assert_eq!(failure.kind, Kind::Value);
    assert_stands_at_the_call(&failure);
    assert!(failure.expected.contains("6 to 72"), "{failure}");
}

#[test]
fn each_other_property_refuses_a_value_that_it_does_not_take() {
    for (call, expected) in [
        ("(row :width -1)", "0 to 10,000"),
        ("(row :height 10001)", "0 to 10,000"),
        ("(percent 101)", "0 to 100"),
        ("(at-most 10001)", "0 to 10000"),
        ("(at-most -1)", "0 to 10000"),
        ("(row :width -1)", "(at-most n)"),
        ("(row :grow 101)", "0 to 100"),
        ("(row :padding 1001)", "0 to 1000"),
        ("(row :gap -1)", "0 to 1000"),
        ("(row :radius 1001)", "0 to 1000"),
        ("(row :align :left)", ":stretch"),
        ("(text :weight :heavy \"a\")", ":bold"),
        ("(text :font :serif \"a\")", ":terminal"),
        ("(text :text-align :middle \"a\")", ":start"),
        ("(text :text-align :middle \"a\")", ":center"),
        ("(text :text-align :middle \"a\")", ":end"),
        ("(row :moves-tab \"결제\")", "the `:id` of a tab"),
        ("(text :find-field 1 \"a\")", "#t or #f"),
    ] {
        let failure = fault_of(&format!("\n{call}"));

        assert_eq!(failure.kind, Kind::Value, "{call}");
        assert_stands_at_the_call(&failure);
        assert!(failure.expected.contains(expected), "{call}: {failure}");
    }
}

#[test]
fn a_value_that_is_no_colour_fails_at_the_value_with_the_two_forms() {
    for (kind, property) in [
        ("row", ":background"),
        ("row", ":hover-background"),
        ("row", ":pressed-background"),
        ("row", ":border"),
        ("row", ":border-top"),
        ("row", ":border-bottom"),
        ("row", ":border-left"),
        ("row", ":border-right"),
        ("row", ":focus-border"),
        ("turning-sign", ":color"),
    ] {
        let before_the_value = format!("({kind} {property} ");

        let failure = fault_of(&format!("\n{before_the_value}\"#33669\")"));

        let at_the_value = u32::try_from(before_the_value.len()).unwrap() + 1;
        assert_eq!(
            (failure.place.line, failure.place.column),
            (2, at_the_value),
            "{failure}"
        );
        for form in ["#rrggbb\"", "#rrggbbaa\""] {
            assert!(failure.expected.contains(form), "{property}: {failure}");
        }
    }
}

#[test]
fn a_value_that_is_no_command_no_text_and_no_tab_fails_with_what_the_property_takes() {
    for (call, expected) in [
        ("(row :on-click 3)", "the name of a command"),
        ("(row :on-double-click 3)", "the name of a command"),
        ("(row :on-secondary-click 3)", "the name of a command"),
        ("(row :label 3)", "a string"),
        ("(text :name-of \"결제\" \"a\")", "an integer"),
    ] {
        let failure = fault_of(&format!("\n{call}"));

        assert_stands_at_the_call(&failure);
        assert!(failure.expected.contains(expected), "{call}: {failure}");
    }
}

#[test]
fn a_value_that_looks_like_a_node_is_none() {
    for value in ["(table :kind :row)", "'(row \"claude\")"] {
        let failure = fault_of(value);

        assert_eq!(failure.kind, Kind::Type);
        assert!(failure.expected.contains("a node"), "{failure}");
    }
}

#[test]
fn a_kind_of_node_that_does_not_exist_is_an_unknown_name() {
    let failure = failure_of("(define-part :agent-list (lambda (view)\n(button \"new\")))");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!((failure.place.line, failure.place.column), (2, 2));
}

#[test]
fn a_place_in_the_tab_bar_is_not_allowed() {
    for place in ["(agent-terminal)", "(drawer)", "(tab-bar)", "(agent-list)"] {
        let failure = failure_of(&format!("(define-part :tab-bar (lambda (view) {place}))"));

        assert_eq!(failure.kind, Kind::NotAllowedHere, "{place}");
    }
}

fn children_of(node: &str) -> usize {
    tree_of(node).nodes()[0].children.len()
}

#[test]
fn a_column_has_one_row_for_each_tab() {
    assert_eq!(
        children_of("(column (map (lambda (tab) (row)) (get view :tabs)))"),
        3
    );
}

#[test]
fn a_child_on_a_condition_that_does_not_hold_is_absent() {
    for child in ["(and shown (agent-list))", "(when shown (agent-list))"] {
        let world = World::with(&window_with(&format!(
            "(let ((shown #f)) (column (agent-terminal) {child}))"
        )));

        let window = &world.runtime.trees().window;
        assert_eq!(window.nodes()[0].children.len(), 1, "{child}");
    }
}

#[test]
fn the_elements_of_a_list_stand_in_its_place() {
    let tree = tree_of("(column (list (text \"a\") (list (text \"b\") #f) '()))");

    assert_eq!(tree.nodes()[0].children.len(), 2);
    assert_eq!(texts_of(&tree), ["a", "b"]);
}

#[test]
fn a_string_as_a_child_fails_with_the_text_to_write() {
    let failure = fault_of("\n(row \"claude\")");

    assert_eq!(failure.kind, Kind::Type);
    assert_stands_at_the_call(&failure);
    assert!(failure.expected.contains("(text \"claude\")"), "{failure}");
}

#[test]
fn another_value_as_a_child_fails() {
    for call in ["(row 3)", "(row #t)", "(row (table :a 1))"] {
        let failure = fault_of(&format!("\n{call}"));

        assert_eq!(failure.kind, Kind::Type, "{call}");
        assert_stands_at_the_call(&failure);
    }
}

#[test]
fn a_window_without_the_agent_terminal_fails() {
    let failure = failure_of(&window_with("(column (tab-bar))"));

    assert_eq!(failure.kind, Kind::Value);
    assert!(
        failure.message.contains("`(agent-terminal)` is missing"),
        "{failure}"
    );
}

#[test]
fn a_drawer_that_opens_without_a_place_fails() {
    let window = window_with("(column (agent-terminal))");
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);

    let failure = failures_with((DEFAULT, &window), &view)
        .unwrap_err()
        .remove(0);

    assert_eq!(failure.kind, Kind::Value);
    assert!(
        failure.message.contains("`(drawer)` is missing"),
        "{failure}"
    );
}

#[test]
fn a_place_that_stands_twice_fails() {
    for place in ["(agent-terminal)", "(drawer)", "(tab-bar)", "(agent-list)"] {
        let failure = failure_of(&window_with(&format!(
            "(column (agent-terminal) {place} {place})"
        )));

        assert_eq!(failure.kind, Kind::Value, "{place}");
        assert!(failure.message.contains(place), "{failure}");
    }
}

#[test]
fn a_drawer_in_another_place_than_under_the_agent_terminal_fails() {
    let closed = view_of(vec![tab(1, "하나")]);
    let open = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    for node in TREES_WITH_A_MISPLACED_DRAWER {
        for view in [&closed, &open] {
            let failure = failures_with((DEFAULT, &window_with(node)), view)
                .unwrap_err()
                .remove(0);

            assert_eq!(failure.kind, Kind::NotAllowedHere, "{node}");
            assert!(failure.message.contains("`(drawer)`"), "{failure}");
        }
    }
}

#[test]
fn a_saved_drawer_beside_the_agent_terminal_is_never_shown() {
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    let mut world = World::seeing("", view);
    let trees = world.runtime.trees().clone();
    let beside = window_with("(row (agent-terminal :grow 1) (drawer :width 400))");

    world
        .runtime
        .take_the_files(Some(read(&[("init.scm", &beside)])));
    while world.runtime.has_work() || world.runtime.wants_a_frame() {
        world.advance();
        assert_eq!(*world.runtime.trees(), trees);
    }

    assert!(world.failure().contains(": not-allowed-here: "));
}

#[test]
fn a_tree_holds_at_most_10000_nodes() {
    let failure = fault_of(
        "(let ((one (text \"\")))
           (column (map (lambda (index) one) (iota 10001))))",
    );

    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.expected.contains("10,000"), "{failure}");
}

#[test]
fn a_string_of_a_tree_holds_at_most_4_kib() {
    let long = "a".repeat(5 * 1_024);
    for node in [
        format!("(text \"{long}\")"),
        format!("(row :label \"{long}\")"),
        format!("(row :on-click '(show \"{long}\"))"),
    ] {
        let failure = fault_of(&node);

        assert_eq!(failure.kind, Kind::Value);
        assert!(failure.expected.contains("4 KiB"), "{failure}");
    }
}

#[test]
fn a_function_in_place_of_a_command_fails() {
    for order in [
        ":on-click (lambda () 1)",
        ":on-click (list 'show car)",
        ":on-secondary-click (lambda () 1)",
    ] {
        let failure = fault_of(&format!("(row {order})"));

        assert_eq!(failure.kind, Kind::Type, "{order}");
        assert!(
            failure
                .expected
                .contains("the name of a command and its arguments"),
            "{failure}"
        );
    }
}

#[test]
fn a_sign_that_turns_has_its_size_and_its_colour() {
    let tree = tree_of("(turning-sign :size 12 :color \"#ff0000\")");

    let NodeKind::TurningSign { size, color } = &tree.nodes()[0].kind else {
        panic!("{tree:?}");
    };
    assert_eq!(size.to_string(), "12");
    assert_eq!(color.map(|color| color.red), Some(0xFF));
}
