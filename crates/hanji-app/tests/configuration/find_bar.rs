#![cfg(test)]

use hanji_app::configuration::names::PartName;
use hanji_app::configuration::search::Search;
use hanji_lisp::Kind;

use crate::drawing::document_of;
use crate::examples::example_with;
use crate::tools::{checked, conditions_of_the_other_views};
use crate::world::{World, failure_of, part_with, tab, texts_of, tree_of, view_of, works};

const FIELD: &str = "(text :find-field #t (get search :text))";
const WRITTEN: &str = "
(define (written given)
  (cond ((string? given) given) ((number? given) (number->string given)) (given \"#t\") (else \"#f\")))";

fn find_bar_with(node: &str) -> String {
    format!("(define-part :find-bar (lambda (view search) {node}))")
}

fn find_bar_that_fails_when(condition: &str) -> String {
    find_bar_with(&format!("(if {condition} (car '()) (row {FIELD}))"))
}

fn search_for(text: &str, place_and_count: Option<(usize, usize)>) -> Search {
    Search {
        text: text.to_owned(),
        count: place_and_count.map(|(_, count)| count),
        place: place_and_count
            .map(|(place, _)| place)
            .filter(|place| *place > 0),
        has_more: false,
    }
}

fn show_the_search(world: &mut World, search: Option<Search>) {
    world.runtime.set_the_search(search);
    world.settle();
}

#[test]
fn the_function_gets_the_view_and_a_table_of_the_search() {
    let texts =
        "(map (lambda (name) (text (written (get search name)))) '(:text :count :place :more))";
    let bar = find_bar_with(&format!(
        "(row {FIELD} (text (get (car (get view :tabs)) :name)) {texts})"
    ));
    let view = view_of(vec![tab(1, "결제")]);
    let mut world = World::seeing("", view);
    world.save(&format!("{WRITTEN} {bar}"));
    let with_more = Search {
        has_more: true,
        ..search_for("e", Some((1, 10_000)))
    };
    for (search, given) in [
        (search_for("error", Some((2, 3))), ["error", "3", "2", "#f"]),
        (Search::default(), ["", "#f", "#f", "#f"]),
        (search_for("zzz", Some((0, 0))), ["zzz", "0", "#f", "#f"]),
        (search_for("error", None), ["error", "#f", "#f", "#f"]),
        (with_more, ["e", "10000", "1", "#t"]),
    ] {
        show_the_search(&mut world, Some(search));

        let shown = world.texts(PartName::FindBar);
        assert_eq!(shown[1], "결제");
        assert_eq!(shown[2..], given);
    }
}

#[test]
fn the_part_is_built_only_while_the_bar_is_open() {
    let built = find_bar_with(&format!("(begin (log-message \"built\") (row {FIELD}))"));
    let mut world = World::with(&built);
    let mut times_built_after_a_new_name = |search: Option<Search>| {
        show_the_search(&mut world, search);
        world.forget();
        world.change_the_view(|view| view.tabs[0].tab.name.push('!'));
        world.count_in_the_log("built")
    };

    assert_eq!(times_built_after_a_new_name(None), 0);
    assert_eq!(times_built_after_a_new_name(Some(Search::default())), 1);
    assert_eq!(times_built_after_a_new_name(None), 0);
}

#[test]
fn a_bar_with_another_count_of_fields_than_one_fails() {
    for node in [
        "(row)".to_owned(),
        "(row (text :find-field #f \"\"))".to_owned(),
        format!("(row {FIELD} {FIELD})"),
    ] {
        let failure = failure_of(&find_bar_with(&node));

        assert_eq!(failure.kind, Kind::Value, "{node}");
        assert!(failure.message.contains(":find-field"), "{failure}");
    }
}

#[test]
fn a_place_of_the_field_in_another_part_or_an_example_is_a_text() {
    let node = "(text :find-field #t \"error\")";
    assert_eq!(texts_of(&tree_of(node)), ["error"]);

    let document = document_of(("find-field-example", &example_with(node)), &["줄"]);

    assert_eq!(document.texts(), ["error"]);
}

#[test]
fn a_bar_that_fails_with_an_empty_field_keeps_the_configuration_out() {
    let mut world = World::with(&part_with("(text \"mine\")"));
    let fails = find_bar_that_fails_when("(string=? (get search :text) \"\")");

    world.save(&fails);

    assert_eq!(world.list(), ["mine"]);
    let notices = world.notices();
    assert!(notices[0].contains("init.scm:1:"), "{notices:?}");
}

#[test]
fn a_bar_that_fails_with_a_match_alone_comes_into_force() {
    works(&find_bar_that_fails_when("(get search :place)"));
}

#[test]
fn a_bar_that_fails_without_a_place_is_found_with_the_empty_field() {
    let node = format!("(row {FIELD} (text (number->string (+ 1 (get search :place)))))");

    let (output, text) = checked("find-bar-no-place", &find_bar_with(&node));

    assert!(text.contains("the empty field"), "{text}");
    assert_eq!(output.status, 1);
}

#[test]
fn a_bar_that_fails_with_one_search_alone_is_found_with_it() {
    let is_error = "(string=? (get search :text) \"error\")";
    let count = "(get search :count)";
    for (number, (condition, told)) in [
        (
            format!("(and {is_error} (not {count}))"),
            "with the text `error` and a count that is not known yet",
        ),
        (
            format!("(eqv? {count} 0)"),
            "with the text `error` and no match",
        ),
        (
            format!("(and (eqv? {count} 3) (= (get search :place) 2))"),
            "with the text `error` and the second of three matches",
        ),
        (
            "(get search :more)".to_owned(),
            "with the text `error` and more matches than are counted",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let fails = find_bar_that_fails_when(&condition);

        let (output, text) = checked(&format!("find-bar-search-{number}"), &fails);

        assert!(text.contains(told), "{condition}: {text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_bar_that_fails_with_one_view_alone_is_found_with_it() {
    let without_a_tab = ("(null? (get view :tabs))".to_owned(), "that has no tab");
    let conditions = conditions_of_the_other_views()
        .into_iter()
        .chain([without_a_tab]);
    for (number, (condition, view)) in conditions.enumerate() {
        let fails = find_bar_that_fails_when(&condition);

        let (output, text) = checked(&format!("find-bar-view-{number}"), &fails);

        assert!(text.contains(view), "{condition}: {text}");
        assert!(text.contains("and the empty field"), "{text}");
        assert_eq!(output.status, 1);
    }
}
