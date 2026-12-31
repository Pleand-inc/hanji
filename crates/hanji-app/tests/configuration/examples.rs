#![cfg(test)]

use hanji_configuration::examples::{BuiltExample, Example, KindOfExample};
use hanji_configuration::layers::Layers;
use hanji_configuration::layout::Scrolls;
use hanji_configuration::loaded::layers_of;
use hanji_configuration::names::{LayerName, PartName};
use hanji_configuration::pipe::shape::{Area, Color, Size};
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Kind;

use crate::world::{
    DEFAULT, LINES, World, area_at, failure_of, language, part_with, read, shipped_with, texts_of,
    window_with, works,
};

const APPEARANCES: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

pub fn example_with(node: &str) -> String {
    format!("(define-example \"줄\" :width 240 :height 60 (lambda (appearance) {node}))")
}

fn layers_with((default, user): (&str, &str)) -> Layers {
    let shipped = shipped_with(default);
    let user = Some(read(&[("init.scm", user)]));
    layers_of(user, (&language(), &shipped), &mut Vec::new()).unwrap()
}

pub fn layers_with_the_user(user: &str) -> Layers {
    layers_with((DEFAULT, user))
}

pub fn built(layers: &mut Layers, name_and_appearance: (&str, Appearance)) -> BuiltExample {
    let built = layers.build_the_example(name_and_appearance, &mut Vec::new());
    built.unwrap().unwrap()
}

fn names_and_layers(layers: &Layers) -> Vec<(String, LayerName)> {
    let examples = layers.examples().into_iter();
    examples
        .map(|example| (example.name, example.layer))
        .collect()
}

#[test]
fn an_example_is_listed_with_what_its_form_gives() {
    let layers = layers_with_the_user(&example_with("(row (text \"결제\"))"));

    let wanted = Example {
        name: "줄".to_owned(),
        kind: KindOfExample::Node,
        size: Size {
            width: 240.0,
            height: 60.0,
        },
        appearance: Appearance::Light,
        layer: LayerName::User,
    };
    assert_eq!(layers.examples(), [wanted]);
}

#[test]
fn an_example_without_one_of_its_sizes_fails_with_the_missing_one() {
    for (given, missing) in [(":height 30", "`:width`"), (":width 240", "`:height`")] {
        let failure = failure_of(&format!(
            "(define-example \"a\" {given} (lambda (appearance) (row)))"
        ));

        assert_eq!(failure.kind, Kind::Value);
        assert!(failure.message.contains(missing), "{failure}");
    }
}

#[test]
fn a_name_or_a_size_out_of_its_range_fails_at_the_argument() {
    let long = format!("\"{}\"", "a".repeat(81));
    let names = [
        "\"\"",
        &long,
        "\"줄\\n단추\"",
        "\"줄\\t단추\"",
        "\"--list\"",
        "1",
    ];
    let sizes = ["0", "10001", "\"30\""];
    let of_a_node = "(lambda (appearance) (row)))";
    let places = [
        ("(define-example ", " :width 1 :height 1 ", of_a_node),
        ("(define-window-example ", " ", "(table))"),
        ("(define-example \"a\" :width ", " :height 1 ", of_a_node),
        ("(define-example \"a\" :width 1 :height ", " ", of_a_node),
    ];
    for (place, wrong) in places
        .into_iter()
        .zip([&names[..], &names, &sizes, &sizes])
        .flat_map(|(place, wrong)| wrong.iter().map(move |wrong| (place, wrong)))
    {
        let (before, between, after) = place;

        let failure = failure_of(&format!("{before}{wrong}{between}{after}"));

        let column = usize::try_from(failure.place.column).unwrap();
        assert_eq!(
            (failure.kind, column),
            (Kind::Value, before.len() + 1),
            "{failure}"
        );
    }
}

#[test]
fn the_outermost_names_and_sizes_are_taken() {
    let longest = "줄".repeat(80);
    let layers = layers_with_the_user(&format!(
        "(define-example \"{longest}\" :width 1 :height 10000 (lambda (appearance) (row)))
         (define-example \"줄\" :width 10000 :height 1 (lambda (appearance) (row)))"
    ));

    let examples = layers.examples().into_iter();
    let taken: Vec<(String, Size)> = examples
        .map(|example| (example.name, example.size))
        .collect();
    let size = |width: f32, height: f32| Size { width, height };
    let wanted = [
        (longest, size(1.0, 10_000.0)),
        ("줄".to_owned(), size(10_000.0, 1.0)),
    ];
    assert_eq!(taken, wanted);
}

#[test]
fn a_form_that_declares_no_example_fails_with_its_fault() {
    let function = "(lambda (appearance) (row))";
    for (arguments, kind, message) in [
        (
            format!(":width 1 :height 1 :depth 1 {function}"),
            Kind::Value,
            "`:depth`",
        ),
        (
            format!(":width 1 :width 1 :height 1 {function}"),
            Kind::Arguments,
            "given twice",
        ),
        (":height 1 :width".to_owned(), Kind::Arguments, "no value"),
        (
            ":width 1 :height 1".to_owned(),
            Kind::Arguments,
            "no function",
        ),
        (
            ":width 1 :height 1 \"row\"".to_owned(),
            Kind::Type,
            "without a function",
        ),
        (
            format!(":width 1 :height 1 {function} {function}"),
            Kind::Arguments,
            "ends with its function",
        ),
    ] {
        let failure = failure_of(&format!("(define-example \"a\" {arguments})"));

        assert_eq!(failure.kind, kind, "{failure}");
        assert!(failure.message.contains(message), "{failure}");
    }
}

#[test]
fn the_function_of_an_example_gets_the_appearance() {
    let node = "(text (if (eq? appearance ':dark) \"밤\" \"낮\"))";
    let mut layers = layers_with_the_user(&example_with(node));

    let texts = APPEARANCES.map(|appearance| {
        let trees = built(&mut layers, ("줄", appearance)).trees;
        texts_of(&trees.window)
    });

    assert_eq!(texts, [["낮"], ["밤"]]);
}

#[test]
fn the_node_of_an_example_fills_its_rectangle() {
    let node = "(row :background \"#dcdce2\")";
    let mut layers = layers_with_the_user(&example_with(node));

    let plan = built(&mut layers, ("줄", Appearance::Light)).plan(LINES);

    let layout = plan.layout(&Scrolls::default());
    let whole = Area::at_the_origin(Size {
        width: 240.0,
        height: 60.0,
    });
    assert_eq!(area_at(&plan, &layout, (PartName::Window, &[])), whole);
    let [row] = plan.trees.window.nodes() else {
        panic!("{:?}", plan.trees.window);
    };
    let ground = Color {
        red: 0xDC,
        green: 0xDC,
        blue: 0xE2,
        alpha: u8::MAX,
    };
    assert_eq!(row.style.background, Some(ground));
}

#[test]
fn an_example_of_the_user_stands_in_the_place_of_the_default_one_with_its_name() {
    let declared = |name: &str, text: &str| {
        format!(
            "(define-example \"{name}\" :width 1 :height 1
               (lambda (appearance) (text \"{text}\")))"
        )
    };
    let of_the_default = ["하나", "둘", "셋"].map(|name| declared(name, "default"));
    let default = format!("{DEFAULT} {}", of_the_default.concat());
    let of_the_user = ["내 줄", "둘"].map(|name| declared(name, "mine"));
    let user = format!("(define (row-of tab) (row)) {}", of_the_user.concat());

    let mut layers = layers_with((&default, &user));

    let listed = [
        ("하나", LayerName::Default),
        ("둘", LayerName::User),
        ("셋", LayerName::Default),
        ("내 줄", LayerName::User),
    ]
    .map(|(name, layer)| (name.to_owned(), layer));
    assert_eq!(names_and_layers(&layers), listed);
    let trees = built(&mut layers, ("둘", Appearance::Light)).trees;
    assert_eq!(texts_of(&trees.window), ["mine"]);
}

#[test]
fn a_name_without_an_example_builds_nothing() {
    let mut layers = layers_with_the_user(&example_with("(row)"));

    let built = layers.build_the_example(("줄임", Appearance::Light), &mut Vec::new());

    assert_eq!(built, None);
}

#[test]
fn two_examples_of_one_name_fail_with_both_lines() {
    let node = example_with("(row)");
    let window = "(define-window-example \"줄\" (table))".to_owned();
    for (first, second) in [
        (&node, &window),
        (&window, &node),
        (&node, &node),
        (&window, &window),
    ] {
        let failure = failure_of(&format!("\n{first}\n\n\n\n\n{second}"));

        assert_eq!(failure.kind, Kind::Duplicate);
        assert_eq!(failure.place.line, 7);
        assert!(failure.message.contains("init.scm:2:"), "{failure}");
    }
}

#[test]
fn the_app_neither_calls_the_function_of_an_example_nor_builds_its_window() {
    let user = format!(
        "{} (define-window-example \"창\" (table :device \"예시\")) {}",
        example_with("(begin (log-message \"예시\") (car '()))"),
        window_with(
            "(if (string=? (get view :device) \"예시\")
               (car '())
               (column (agent-list) (agent-terminal)))"
        )
    );
    let mut layers = layers_with_the_user(&user);
    for name in ["줄", "창"] {
        let built = layers.build_the_example((name, Appearance::Light), &mut Vec::new());
        assert!(matches!(built, Some(Err(_))), "{name}: {built:?}");
    }

    let world = World::with(&user);

    assert!(world.runtime.layers().user.is_some());
    assert_eq!(world.count_in_the_log("예시"), 0);
}

#[test]
fn a_wrong_form_of_an_example_refuses_the_configuration_with_its_place() {
    let mut world = World::with("");

    world.save(&format!(
        "{}\n(define-example \"줄\" :width 240 (lambda (appearance) (row)))",
        part_with("(text \"mine\")")
    ));

    assert_eq!(world.list()[0], "default list");
    let notices = world.notices();
    assert!(
        notices[0].contains("init.scm:2:1 쓸 수 없는 값이에요"),
        "{notices:?}"
    );
}

#[test]
fn an_example_in_force_changes_no_part_of_the_window() {
    let settled = works(&example_with("(row (text \"mine\"))"));

    assert_eq!(settled.drawing.trees, *World::with("").runtime.trees());
}
