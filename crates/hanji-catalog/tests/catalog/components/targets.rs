#![cfg(test)]

use hanji_catalog::components::fault::ComponentFault;
use hanji_catalog::components::targets::{
    Target, faults_in_the_backgrounds, faults_in_the_names, faults_in_the_sizes, targets_in,
};
use hanji_catalog::examples::BuiltExamples;
use hanji_catalog::property::Property;
use hanji_catalog::tokens::written::WrittenTokens;
use hanji_configuration::layout::Scrolls;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;

use crate::components::drawn::{assert_near, shipped_with_the_node};
use crate::world::{changed, shipped, shipped_with};

const BUTTON: &str = "단추/새 탭";
const LABEL_OF_THE_BUTTON: &str = "\n     :label label";
const WORDS_OF_THE_BUTTON: &str = "\n     (text
      :grow 1
      :size (get sizes :text-small)
      :color (get look :color-text-primary)
      :text-align :center
      words)";

fn examples(shipped: &Shipped) -> BuiltExamples {
    BuiltExamples::of(shipped).unwrap()
}

fn small_button(width: f32, height: f32) -> ComponentFault {
    ComponentFault::TargetTooSmall {
        example: BUTTON.to_owned(),
        command: "new-tab".to_owned(),
        size: Size { width, height },
    }
}

fn has_the_size_of_its_component(target: &Target) -> bool {
    let Size { width, height } = target.size;
    if target.command == "save-setting" {
        (width, height) == (44.0, 24.0)
    } else if target.command != "select-tab" {
        (width, height) == (56.0, 28.0)
    } else if target.example.starts_with("탭 줄/") {
        width > 24.0 && (height - 28.0).abs() < f32::EPSILON
    } else {
        (width, height) == (224.0, 46.0)
    }
}

#[test]
fn each_committed_target_has_the_size_of_its_component() {
    let examples = examples(&shipped());

    let targets = targets_in(&examples);

    assert_eq!(targets.len(), 408);
    for target in &targets {
        assert!(has_the_size_of_its_component(target), "{target:?}");
    }
    assert_eq!(faults_in_the_sizes(&examples), []);
}

#[test]
fn a_target_that_is_too_low_or_too_narrow_is_named_with_its_command() {
    let low = shipped_with(("tokens.scm", ":size-control 28"), ":size-control 20");
    let narrow = shipped_with(("tokens.scm", ":size-button 56"), ":size-button 20");

    let of_the_low = faults_in_the_sizes(&examples(&low));
    let of_the_narrow = faults_in_the_sizes(&examples(&narrow));

    assert!(
        of_the_low.contains(&small_button(56.0, 20.0)),
        "{of_the_low:#?}"
    );
    assert!(
        of_the_narrow.contains(&small_button(20.0, 28.0)),
        "{of_the_narrow:#?}"
    );
}

#[test]
fn a_choice_that_its_frame_makes_too_low_is_named_with_its_command() {
    let shipped = shipped_with(("tokens.scm", ":spacing-track 2"), ":spacing-track 3");

    let faults = faults_in_the_sizes(&examples(&shipped));

    let of_the_choice = ComponentFault::TargetTooSmall {
        example: "고르는 칸/고른 것".to_owned(),
        command: "save-setting".to_owned(),
        size: Size {
            width: 44.0,
            height: 22.0,
        },
    };
    assert!(faults.contains(&of_the_choice), "{faults:#?}");
}

#[test]
fn a_row_that_the_list_cuts_counts_by_its_whole_box() {
    let name = "에이전트 목록/넘치는 목록";
    let shipped = shipped_with(("tokens.scm", ":spacing-rows 2"), ":spacing-rows 6");
    let examples = examples(&shipped);

    let plan = &examples.named(name, Appearance::Light).unwrap().plan;
    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    let mut rows = placed.filter(|placed| {
        let node = plan.node(placed.node).unwrap();
        node.on_double_click.is_some()
    });
    let sixth = rows.nth(5).unwrap();
    assert_near(sixth.seen.unwrap().height, 8.0);

    let targets = targets_in(&examples).into_iter();
    let rows = targets.filter(|target| target.example == name && target.command == "select-tab");
    let sixth = rows.into_iter().nth(5).unwrap();
    assert_eq!((sixth.size.width, sixth.size.height), (224.0, 46.0));
    assert_eq!(faults_in_the_sizes(&examples), []);
}

#[test]
fn each_committed_target_has_a_name() {
    assert_eq!(faults_in_the_names(&examples(&shipped())), []);
}

#[test]
fn each_committed_target_has_the_background_of_the_shown_while_it_is_pressed() {
    let shipped = shipped();
    let written = WrittenTokens::of(&shipped).unwrap();
    let examples = examples(&shipped);

    for built in &examples.all {
        let shown = written.color("color-background-shown", built.appearance);
        let placed = built.plan.layout(&Scrolls::default()).placed.into_iter();
        let nodes = placed.map(|placed| built.plan.node(placed.node).unwrap());
        for target in nodes.filter(|node| node.on_click.is_some()) {
            assert_eq!(target.style.pressed_background, shown, "{}", built.name);
        }
    }
    assert_eq!(faults_in_the_backgrounds(&examples), []);
}

#[test]
fn a_target_without_one_of_the_two_backgrounds_is_named_with_the_property() {
    for (held, missing) in [
        (":pressed-background", Property::HoverBackground),
        (":hover-background", Property::PressedBackground),
    ] {
        let node = format!(
            "(row :on-click (list 'new-tab) {held} (get look :color-background-shown)
               (text \"닫기\"))"
        );
        let shipped = shipped_with_the_node(&node, (60, 40));

        let faults = faults_in_the_backgrounds(&examples(&shipped));

        assert_eq!(
            faults,
            [ComponentFault::TargetWithoutABackground {
                example: "시험".to_owned(),
                command: "new-tab".to_owned(),
                property: missing,
            }]
        );
    }
}

#[test]
fn a_target_without_a_letter_in_its_label_and_in_its_texts_is_named() {
    for (words, label) in [
        ("", ""),
        ("", ":label \"\""),
        ("(text \"+\")", ""),
        ("(text \"닫기\")", ":label \"1\""),
        ("(text \"닫기\")", ":label \" \""),
        ("(column (text \"닫기\"))", ":label \"\""),
    ] {
        let node = format!("(row :on-click (list 'new-tab) {label} {words})");

        let faults = faults_in_the_names(&examples(&shipped_with_the_node(&node, (60, 40))));

        assert_eq!(
            faults,
            [ComponentFault::TargetWithoutAName {
                example: "시험".to_owned(),
                command: "new-tab".to_owned(),
            }],
            "{label} {words}"
        );
    }
}

#[test]
fn a_button_that_the_app_reads_without_a_name_is_named() {
    let an_empty_label = "\n     :label \"\"";

    for (label, words) in [
        ("", ""),
        (an_empty_label, ""),
        (an_empty_label, WORDS_OF_THE_BUTTON),
    ] {
        let with_the_label = shipped_with(("components.scm", LABEL_OF_THE_BUTTON), label);
        let place_of_the_words = ("components.scm", WORDS_OF_THE_BUTTON);
        let shipped = changed(with_the_label, place_of_the_words, words);

        let faults = faults_in_the_names(&examples(&shipped));

        let of_the_button = ComponentFault::TargetWithoutAName {
            example: BUTTON.to_owned(),
            command: "new-tab".to_owned(),
        };
        assert!(faults.contains(&of_the_button), "{faults:#?}");
    }
}

#[test]
fn a_target_is_named_by_its_label_or_without_one_by_a_text_inside_it() {
    for (words, label) in [("", ":label \"닫기\""), ("(column (text \"닫기\"))", "")] {
        let node = format!("(row :on-click (list 'new-tab) {label} {words})");

        let faults = faults_in_the_names(&examples(&shipped_with_the_node(&node, (60, 40))));

        assert_eq!(faults, [], "{label} {words}");
    }
}
