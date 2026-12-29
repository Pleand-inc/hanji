#![cfg(test)]

use hanji_configuration::examples::{BuiltExample, KindOfExample};
use hanji_configuration::layout::Scrolls;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::PlaceName;
use hanji_lisp::Kind;

use crate::examples::{built, layers_with_the_user};
use crate::world::{LINES, failure_of, part_with, texts_of};

const HOLDS: &str = "holds";

const EACH_NAME_GIVEN: &str = "(table
  :tabs (list
    (table)
    (table :id 7 :name \"결제\" :folder \"~/b\" :place \"refund\" :condition :ended
           :status :blocked :kind :auth :message \"말\" :seen #t :drawer #t))
  :selected 7
  :focus :drawer
  :window (table :width 500 :height 400 :focused #f)
  :appearance :dark
  :connection :lost
  :device \"다른 컴퓨터\"
  :font-size 20
  :first-file \"~/c/init.scm\")";

const HOLDS_WITH_EACH_NAME_GIVEN: [&str; 20] = [
    "(= (length (get view :tabs)) 2)",
    "(= (get (cadr (get view :tabs)) :id) 7)",
    "(equal? (get (cadr (get view :tabs)) :name) \"결제\")",
    "(equal? (get (cadr (get view :tabs)) :folder) \"~/b\")",
    "(equal? (get (cadr (get view :tabs)) :place) \"refund\")",
    "(eq? (get (cadr (get view :tabs)) :condition) ':ended)",
    "(eq? (get (cadr (get view :tabs)) :status) ':blocked)",
    "(eq? (get (cadr (get view :tabs)) :kind) ':auth)",
    "(equal? (get (cadr (get view :tabs)) :message) \"말\")",
    "(eq? (get (cadr (get view :tabs)) :seen) #t)",
    "(eq? (get (cadr (get view :tabs)) :drawer) #t)",
    "(= (get view :selected) 7)",
    "(eq? (get view :focus) ':drawer)",
    "(= (get (get view :window) :width) 500)",
    "(= (get (get view :window) :height) 400)",
    "(eq? (get (get view :window) :focused) #f)",
    "(eq? (get view :appearance) ':dark)",
    "(eq? (get view :connection) ':lost)",
    "(and (equal? (get view :device) \"다른 컴퓨터\") (= (get view :font-size) 20))",
    "(equal? (get view :first-file) \"~/c/init.scm\")",
];

const HOLDS_WITH_A_TAB_ALONE: [&str; 20] = [
    "(= (length (get view :tabs)) 1)",
    "(= (get (car (get view :tabs)) :id) 1)",
    "(equal? (get (car (get view :tabs)) :name) \"탭 1\")",
    "(equal? (get (car (get view :tabs)) :folder) \"~/\")",
    "(equal? (get (car (get view :tabs)) :place) \"\")",
    "(eq? (get (car (get view :tabs)) :condition) ':running)",
    "(eq? (get (car (get view :tabs)) :status) #f)",
    "(eq? (get (car (get view :tabs)) :kind) #f)",
    "(eq? (get (car (get view :tabs)) :message) #f)",
    "(eq? (get (car (get view :tabs)) :seen) #f)",
    "(eq? (get (car (get view :tabs)) :drawer) #f)",
    "(= (get view :selected) 1)",
    "(eq? (get view :focus) ':agent)",
    "(= (get (get view :window) :width) 1200)",
    "(= (get (get view :window) :height) 800)",
    "(eq? (get (get view :window) :focused) #t)",
    "(eq? (get view :appearance) ':light)",
    "(eq? (get view :connection) ':attached)",
    "(equal? (get view :device) \"이 컴퓨터\")",
    "(equal? (get view :first-file) \"~/.config/hanji/init.scm\")",
];

fn declared(view: &str) -> String {
    format!("(define-window-example \"창\" {view})")
}

fn drawn(user: &str) -> BuiltExample {
    let mut layers = layers_with_the_user(user);
    let [example] = &layers.examples()[..] else {
        panic!("{user} declares another number of examples");
    };
    assert_eq!(example.kind, KindOfExample::Window);
    let built = built(&mut layers, (&example.name, example.appearance));
    assert_eq!(built.size, example.size);
    built
}

fn texts_of_the_list(user: &str) -> Vec<String> {
    texts_of(&drawn(user).trees.agent_list.unwrap())
}

fn assert_each_holds(conditions: &[&str], user: &str) {
    let texts = conditions.iter().map(|condition| {
        let written = condition.replace('"', "\\\"");
        format!("(text (if {condition} \"{HOLDS}\" \"{written}\"))")
    });
    let texts: Vec<String> = texts.collect();
    let list = part_with(&format!("(column {})", texts.concat()));

    let shown = texts_of_the_list(&format!("{list} {user}"));

    assert_eq!(shown, vec![HOLDS; conditions.len()]);
}

fn size(width: f32, height: f32) -> Size {
    Size { width, height }
}

#[test]
fn a_window_example_is_built_with_the_parts_of_the_user() {
    let list = part_with("(text \"내 목록\")");

    let shown = texts_of_the_list(&format!("{list} {}", declared("(table)")));

    assert_eq!(shown, ["내 목록"]);
}

#[test]
fn each_name_that_the_view_gives_reaches_the_parts() {
    assert_each_holds(&HOLDS_WITH_EACH_NAME_GIVEN, &declared(EACH_NAME_GIVEN));
}

#[test]
fn each_name_that_the_view_leaves_out_has_its_value() {
    let with_a_tab = declared("(table :tabs (list (table)))");
    assert_each_holds(&HOLDS_WITH_A_TAB_ALONE, &with_a_tab);

    let without_a_tab = [
        "(null? (get view :tabs))",
        "(eq? (get view :selected) #f)",
        "(= (get view :font-size) 20)",
    ];
    let user = format!("(set-options! :font-size 20) {}", declared("(table)"));
    assert_each_holds(&without_a_tab, &user);
}

#[test]
fn a_side_of_the_window_that_is_left_out_has_its_size() {
    for (window, wanted) in [
        ("(table :width 480)", size(480.0, 800.0)),
        ("(table :height 320)", size(1_200.0, 320.0)),
        (
            "(table :width 10000 :height 10000)",
            size(10_000.0, 10_000.0),
        ),
    ] {
        let built = drawn(&declared(&format!("(table :window {window})")));

        assert_eq!(built.size, wanted, "{window}");
    }
}

fn assert_fails_at_the_form(view: &str, named: &str) {
    let failure = failure_of(&format!("\n{}", declared(view)));

    assert_eq!(failure.kind, Kind::Value, "{view}: {failure}");
    let place = (failure.place.line, failure.place.column);
    assert_eq!(place, (2, 1), "{view}: {failure}");
    assert!(failure.message.contains(named), "{view}: {failure}");
}

#[test]
fn a_name_that_the_view_does_not_have_fails() {
    for (view, name) in [
        ("(table :colour :dark)", ":colour"),
        ("(table :tabs (list (table :state :done)))", ":state"),
        ("(table :window (table :depth 3))", ":depth"),
    ] {
        assert_fails_at_the_form(view, name);
    }
}

#[test]
fn a_value_that_its_name_does_not_allow_fails() {
    for (name, values) in [
        (":tabs", &["1", "(list 1)"][..]),
        (":selected", &["0", "\"1\""]),
        (":focus", &[":list"]),
        (":window", &["1"]),
        (":appearance", &[":sepia"]),
        (":connection", &[":waiting"]),
        (":device", &["1"]),
        (":first-file", &["1"]),
        (":font-size", &["5", "73", "\"14\""]),
    ] {
        for value in values {
            assert_fails_at_the_form(&format!("(table {name} {value})"), "");
        }
    }
    for (name, values) in [
        (":width", &["479", "10001"][..]),
        (":height", &["319", "10001"]),
        (":focused", &["1"]),
    ] {
        for value in values {
            let view = format!("(table :window (table {name} {value}))");
            assert_fails_at_the_form(&view, name);
        }
    }
    for (name, value) in [
        (":id", "0"),
        (":name", "1"),
        (":folder", "1"),
        (":place", "#f"),
        (":condition", ":waiting"),
        (":condition", "#f"),
        (":status", ":waiting"),
        (":kind", ":waiting"),
        (":message", "1"),
        (":seen", "1"),
        (":drawer", "\"open\""),
    ] {
        let view = format!("(table :tabs (list (table {name} {value})))");
        assert_fails_at_the_form(&view, name);
    }
}

#[test]
fn two_tabs_of_one_number_fail() {
    let view = "(table :tabs (list (table :id 3) (table :id 3)))";

    assert_fails_at_the_form(view, "`:id` 3");
}

#[test]
fn a_shown_tab_that_is_not_there_fails() {
    for view in [
        "(table :selected 9)",
        "(table :tabs (list (table)) :selected 9)",
        "(table :tabs (list (table)) :selected #f)",
    ] {
        assert_fails_at_the_form(view, "`:selected`");
    }
}

#[test]
fn a_narrow_dark_window_has_its_open_drawer_under_the_agent_terminal() {
    let view = "(table
      :tabs (list (table :drawer #t))
      :focus :drawer
      :window (table :width 480 :height 320)
      :appearance :dark)";
    let user = declared(view);
    let example = layers_with_the_user(&user).examples().remove(0);
    assert_eq!(example.appearance, Appearance::Dark);

    let plan = drawn(&user).plan(LINES);

    assert_eq!(plan.size, size(480.0, 320.0));
    let layout = plan.layout(&Scrolls::default());
    let [agent, drawer] = [PlaceName::AgentTerminal, PlaceName::Drawer]
        .map(|name| plan.place_of(&layout, name).unwrap());
    assert!(agent.height > 0.0, "{agent:?}");
    assert_eq!(drawer.y, agent.y + agent.height);
    assert_eq!(drawer.y + drawer.height, 320.0);
}

#[test]
fn a_drawer_of_a_tab_that_is_not_shown_stays_closed() {
    let view = "(table :tabs (list (table) (table :drawer #t)))";

    assert!(!drawn(&declared(view)).is_the_drawer_open);
}
