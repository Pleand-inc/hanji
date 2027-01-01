#![cfg(test)]

use hanji_configuration::drawn_shape::{PlaceOfASample, Shape};
use hanji_configuration::layout::Scrolls;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Kind;

use crate::drawing::document_of;
use crate::examples::{built, example_with, layers_with_the_user};
use crate::lines_on_the_window::with_the_settings;
use crate::world::{World, failure_of, part_with, window_with, works};

const PLAIN: Color = Color {
    red: 1,
    green: 1,
    blue: 1,
    alpha: 255,
};
const TWO_SAMPLES: &str = "(column (terminal-sample) (row (terminal-sample)))";

fn settings_with(node: &str) -> String {
    format!("(define-part :settings (lambda (view options) {node}))")
}

fn samples_in(shapes: &[Shape]) -> Vec<PlaceOfASample> {
    let samples = shapes.iter().flat_map(|shape| match shape {
        Shape::TerminalSample(place) => vec![*place],
        Shape::Group { shapes, .. } => samples_in(shapes),
        Shape::Fill { .. }
        | Shape::Outline { .. }
        | Shape::Text { .. }
        | Shape::Field(_)
        | Shape::TurningSign { .. } => Vec::new(),
    });
    samples.collect()
}

fn shapes_over_the_terminals(sample: &str) -> Vec<Shape> {
    let world = World::with(&settings_with(&format!(
        "(column :padding 10 :align :start {sample})"
    )));
    let plan = with_the_settings(world).plan();
    let scrolls = Scrolls::default();
    let mut layout = plan.layout(&scrolls);
    let over_the_terminals = Area {
        x: 200.0,
        y: 30.0,
        width: 1_000.0,
        height: 770.0,
    };
    plan.lay_out_over_the_window(
        (&mut layout, PartName::Settings),
        (&scrolls, over_the_terminals),
    );
    let shapes = plan.shapes(&layout, (None, PLAIN));
    let in_the_region = |shape: &Shape| match shape {
        Shape::Group { shapes, .. } => shapes.clone(),
        Shape::Fill { .. }
        | Shape::Outline { .. }
        | Shape::Text { .. }
        | Shape::Field(_)
        | Shape::TerminalSample(_)
        | Shape::TurningSign { .. } => vec![shape.clone()],
    };
    shapes.iter().flat_map(in_the_region).collect()
}

#[test]
fn a_sample_in_another_part_than_the_settings_is_not_allowed() {
    let sample = "(column (terminal-sample))";
    for part in [
        part_with(sample),
        window_with("(column (agent-terminal) (terminal-sample))"),
        format!("(define-part :tab-bar (lambda (view) {sample}))"),
        format!("(define-part :find-bar (lambda (view search) {sample}))"),
        format!("(define-part :first-start (lambda (view folders) {sample}))"),
    ] {
        let failure = failure_of(&part);

        assert_eq!(failure.kind, Kind::NotAllowedHere, "{part}");
        assert!(
            failure.expected.contains("the part `:settings`"),
            "{failure}"
        );
    }
}

#[test]
fn a_place_of_the_window_is_not_allowed_in_the_settings() {
    let failure = failure_of(&settings_with("(column (agent-terminal))"));

    assert_eq!(failure.kind, Kind::NotAllowedHere);
    assert!(failure.expected.contains("the part `:window`"), "{failure}");
}

#[test]
fn the_settings_hold_one_sample_or_none() {
    for node in ["(row)", "(column (row (terminal-sample)))"] {
        works(&settings_with(node));
    }

    let failure = failure_of(&settings_with(TWO_SAMPLES));

    assert_eq!(failure.kind, Kind::Value);
    assert!(
        failure
            .message
            .contains("`(terminal-sample)` stands 2 times"),
        "{failure}"
    );
}

#[test]
fn an_example_holds_one_sample_and_fails_with_two() {
    let mut layers = layers_with_the_user(&example_with("(row (terminal-sample))"));
    built(&mut layers, ("줄", Appearance::Light));

    let mut layers = layers_with_the_user(&example_with(TWO_SAMPLES));
    let fault = layers
        .build_the_example(("줄", Appearance::Light), &mut Vec::new())
        .unwrap()
        .unwrap_err();

    assert_eq!(fault.failure.kind, Kind::Value);
}

#[test]
fn a_sample_takes_what_says_where_it_stands_and_nothing_that_says_what_it_shows() {
    for refused in [
        ":gap 4",
        ":align :center",
        ":size 14",
        ":color \"#ffffff\"",
        ":weight :bold",
    ] {
        let failure = failure_of(&settings_with(&format!(
            "(row (terminal-sample {refused}))"
        )));

        assert_eq!(failure.kind, Kind::Arguments, "{refused}");
        for taken in [":height", ":padding", ":radius"] {
            assert!(failure.message.contains(taken), "{failure}");
        }
    }
    let with_a_child = failure_of(&settings_with("(row (terminal-sample (row)))"));
    assert_eq!(with_a_child.kind, Kind::Arguments, "{with_a_child}");
}

#[test]
fn a_sample_is_drawn_at_its_place_with_its_corners_and_its_room() {
    let shapes =
        shapes_over_the_terminals("(terminal-sample :width 300 :height 80 :radius 6 :padding 12)");

    let area = Area {
        x: 210.0,
        y: 40.0,
        width: 300.0,
        height: 80.0,
    };
    assert_eq!(
        samples_in(&shapes),
        [PlaceOfASample {
            area,
            radius: 6.0,
            padding: 12.0,
        }]
    );
}

#[test]
fn a_ground_stands_behind_a_sample_only_where_its_node_names_one() {
    for (named, count) in [("", 0), (":background \"#dcdce2\"", 1)] {
        let shapes = shapes_over_the_terminals(&format!("(terminal-sample :height 80 {named})"));

        let is_a_ground = |shape: &&Shape| matches!(shape, Shape::Fill { .. });
        assert_eq!(shapes.iter().filter(is_a_ground).count(), count, "{named}");
        assert_eq!(samples_in(&shapes).len(), 1, "{named}");
    }
}

#[test]
fn a_sample_without_a_height_takes_what_is_left_over_in_its_column() {
    let samples = samples_in(&shapes_over_the_terminals(
        "(row :height 50) (terminal-sample)",
    ));

    let heights: Vec<f32> = samples.iter().map(|sample| sample.area.height).collect();
    assert_eq!(heights, [700.0]);
}

#[test]
fn a_document_shows_a_sample_as_a_ground_of_the_terminal_without_letters() {
    let sample = "(terminal-sample :width 200 :height 40 :background \"#dcdce2\")";
    let init = format!(
        "(set-options! :light-colors (table :background \"#fefefe\")
                       :dark-colors (table :background \"#101010\"))
         {}",
        example_with(&format!("(row :align :start {sample})"))
    );

    for (appearance, of_the_terminal) in [("light", "#fefefe"), ("dark", "#101010")] {
        let document = document_of(
            ("document-sample", &init),
            &["--appearance", appearance, "줄"],
        );

        let grounds = document.of_the_class("ground");
        let [ground] = grounds.as_slice() else {
            panic!("{grounds:?}");
        };
        assert_eq!(ground.styled("background"), of_the_terminal);
        assert_eq!((ground.seen.width, ground.seen.height), (200.0, 40.0));
        assert_eq!(document.of_the_class("text").len(), 0);
    }
}
