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
use hanji_configuration::tree::Node;

use crate::components::drawn::{assert_near, shipped_with_the_node};
use crate::world::{shipped, shipped_with};

const BUTTON: &str = "단추/새 탭";
const LABEL_OF_THE_BUTTON: &str = "\n   :label words";
const CLICK_OF_THE_BUTTON: &str = "\n   :on-click (list command)";
const WORDS_OF_THE_BUTTON: &str = "\n   (text
    :grow 1
    :size text-small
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

fn is_a_row_of_a_command(example: &str) -> bool {
    example.starts_with("명령의 줄/") || example.starts_with("명령 찾기/")
}

fn sizes_of_its_component(target: &Target) -> &'static [(f32, f32)] {
    if is_a_row_of_a_command(&target.example) {
        return &[(552.0, 36.0)];
    }
    let is_a_button = target.example.starts_with("단추/") || target.example.starts_with("탭 줄/");
    match target.command.as_str() {
        "save-setting" => &[(44.0, 24.0), (64.0, 24.0), (40.0, 24.0)],
        "make-font-smaller" | "make-font-larger" => &[(28.0, 24.0)],
        "choose-new-tab-folder"
        | "choose-font-family"
        | "open-settings-agent"
        | "open-settings-file" => &[(464.0, 52.0), (600.0, 52.0), (192.0, 52.0)],
        "select-tab" => &[(224.0, 46.0)],
        "new-tab" if !is_a_button => &[(192.0, 32.0), (184.0, 32.0)],
        "choose-tab-folder" => &[(184.0, 32.0)],
        "open-settings" => &[(224.0, 32.0), (184.0, 32.0)],
        "select-tab-to-check" => &[(224.0, 32.0)],
        "open-folders" | "close-settings" => &[(28.0, 32.0)],
        "choose-start-folder" | "choose-other-start-folder" => &[(440.0, 56.0), (432.0, 56.0)],
        "start-in-chosen-folder" => &[(440.0, 40.0), (432.0, 40.0)],
        _ => &[(56.0, 28.0)],
    }
}

fn has_the_size_of_its_component(target: &Target) -> bool {
    let Size { width, height } = target.size;
    if target.command == "select-tab" && target.example.starts_with("탭 줄/") {
        return width > 24.0 && (height - 28.0).abs() < f32::EPSILON;
    }
    sizes_of_its_component(target).contains(&(width, height))
}

#[test]
fn each_committed_target_has_the_size_of_its_component() {
    let examples = examples(&shipped());

    let targets = targets_in(&examples);

    assert_eq!(targets.len(), 506);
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
fn a_choice_that_its_track_makes_too_low_is_named_with_its_command() {
    let shipped = shipped_with(("tokens.scm", ":spacing-track 2"), ":spacing-track 3");

    let faults = faults_in_the_sizes(&examples(&shipped));

    let of_the_choice = ComponentFault::TargetTooSmall {
        example: "고르는 칸/고른 것".to_owned(),
        command: "save-setting".to_owned(),
        size: Size {
            width: 64.0,
            height: 22.0,
        },
    };
    assert!(faults.contains(&of_the_choice), "{faults:#?}");
}

#[test]
fn a_switch_that_its_knob_makes_too_low_is_named_with_its_command() {
    let shipped = shipped_with(("tokens.scm", ":size-knob 20"), ":size-knob 18");

    let faults = faults_in_the_sizes(&examples(&shipped));

    let of_the_switch = ComponentFault::TargetTooSmall {
        example: "스위치/켬".to_owned(),
        command: "save-setting".to_owned(),
        size: Size {
            width: 40.0,
            height: 22.0,
        },
    };
    assert!(faults.contains(&of_the_switch), "{faults:#?}");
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
    let fourth = rows.nth(3).unwrap();
    assert_near(fourth.seen.unwrap().height, 22.0);

    let targets = targets_in(&examples).into_iter();
    let rows = targets.filter(|target| target.example == name && target.command == "select-tab");
    let fourth = rows.into_iter().nth(3).unwrap();
    assert_eq!((fourth.size.width, fourth.size.height), (224.0, 46.0));
    assert_eq!(faults_in_the_sizes(&examples), []);
}

#[test]
fn each_committed_target_has_a_name() {
    assert_eq!(faults_in_the_names(&examples(&shipped())), []);
}

fn background_of_a_press_on(example: &str, target: &Node) -> &'static str {
    if is_a_row_of_a_command(example) {
        return "color-background-shown";
    }
    let label = target.label.as_deref().unwrap_or_default();
    let command = target.on_click.as_ref().map(|order| order.command.as_str());
    match command {
        Some("save-setting") if label.ends_with(", 켬") => "color-background-off",
        Some("save-setting") if label.ends_with(", 끔") => "color-background-accent",
        Some("save-setting" | "make-font-smaller" | "make-font-larger") => "color-background-thumb",
        Some("start-in-chosen-folder") => "color-background-accent-pressed",
        _ => "color-background-shown",
    }
}

#[test]
fn each_committed_target_has_the_background_of_what_it_becomes_while_it_is_pressed() {
    let shipped = shipped();
    let written = WrittenTokens::of(&shipped).unwrap();
    let examples = examples(&shipped);

    for built in &examples.all {
        let placed = built.plan.layout(&Scrolls::default()).placed.into_iter();
        let nodes = placed.map(|placed| built.plan.node(placed.node).unwrap());
        for target in nodes.filter(|node| node.on_click.is_some()) {
            let token = background_of_a_press_on(&built.name, target);
            assert_eq!(
                target.style.pressed_background,
                written.color(token, built.appearance),
                "{} {:?}",
                built.name,
                target.label
            );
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
        let button_with = |label: &str, words: &str| format!("{label}{CLICK_OF_THE_BUTTON}{words}");
        let as_committed = button_with(LABEL_OF_THE_BUTTON, WORDS_OF_THE_BUTTON);
        let shipped = shipped_with(
            ("components.scm", &as_committed),
            &button_with(label, words),
        );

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
