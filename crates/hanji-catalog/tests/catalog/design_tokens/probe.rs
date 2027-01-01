#![cfg(test)]

use std::collections::BTreeSet;

use hanji_catalog::examples::BuiltExamples;
use hanji_catalog::property::Property;
use hanji_catalog::tokens::fault::TokenFault;
use hanji_catalog::tokens::probe::{Change, Probe, Probed, changes_between};
use hanji_catalog::tokens::written::WrittenTokens;
use hanji_configuration::layout::NodePlace;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Length, Node, NodeKind, Tree};

use crate::world::{shipped, shipped_with};

const LAST_SIZE: &str = ":radius-group 10";
const BORDER_OF_THE_BUTTON: &str = ":align :center\n     :border (get look :color-border-edge)";
const BACKGROUNDS_OF_THE_BUTTON: &str = ":border (get look :color-border-edge)
     :hover-background (get look :color-background-hover)
     :pressed-background (get look :color-background-shown)";
const SIZES_OF_THE_BUTTON: &str = "(lambda (words command look)
    (row
     :width (get sizes :size-button)
     :height (get sizes :size-control)
     :padding (get sizes :spacing-control)";
const RADIUS_OF_THE_BUTTON: &str = ":radius (get sizes :radius-control)\n     :align :center\n     \
                                    :border (get look :color-border-edge)";
const TEXT_OF_THE_BUTTON: &str =
    ":size (get sizes :text-small)\n      :color (get look :color-text-primary)\n      :text-align";
const BACKGROUND_OF_THE_ROW: &str = ":background (background-of shown look)";
const MARK_OF_A_TAB_THAT_WAITS: &str = "◆";

type PlaceInAnExample = (String, bool, (PartName, usize));

fn place_in((example, appearance): (&str, Appearance), node: NodePlace) -> PlaceInAnExample {
    let is_dark = appearance == Appearance::Dark;
    (example.to_owned(), is_dark, (node.part, node.number))
}

fn places_of(changes: &[Change]) -> BTreeSet<PlaceInAnExample> {
    let changes = changes.iter();
    changes
        .map(|change| place_in((&change.example, change.appearance), change.node))
        .collect()
}

fn places_where_in_a_tree(
    is_wanted: impl Fn((&Tree, usize)) -> bool,
) -> BTreeSet<PlaceInAnExample> {
    let examples = BuiltExamples::of(&shipped()).unwrap();
    let mut places = BTreeSet::new();
    for built in &examples.all {
        for part in PartName::ALL {
            let Some(tree) = built.plan.tree(part) else {
                continue;
            };
            for number in 0..tree.nodes().len() {
                if is_wanted((tree, number)) {
                    let node = NodePlace { part, number };
                    places.insert(place_in((&built.name, built.appearance), node));
                }
            }
        }
    }
    places
}

fn places_where(is_wanted: impl Fn(&Node) -> bool) -> BTreeSet<PlaceInAnExample> {
    places_where_in_a_tree(|(tree, number)| tree.node(number).is_some_and(&is_wanted))
}

fn shows_that_a_tab_waits(node: &Node) -> bool {
    if let NodeKind::Text(text) = &node.kind {
        text.text == MARK_OF_A_TAB_THAT_WAITS
    } else {
        false
    }
}

fn probed(shipped: &Shipped, token: &str) -> Probed {
    let written = WrittenTokens::of(shipped).unwrap();
    let before = BuiltExamples::of(shipped).unwrap();
    Probed::of(token.to_owned(), (shipped, &written), &before).unwrap()
}

fn faults_of_the_token(shipped: &Shipped, token: &str) -> Vec<TokenFault> {
    probed(shipped, token).faults()
}

fn changes_the_button(token: &str, appearance: Appearance, property: Property) -> TokenFault {
    TokenFault::ChangesAnotherKind {
        token: token.to_owned(),
        example: "단추/새 탭".to_owned(),
        appearance,
        property,
    }
}

#[test]
fn each_committed_token_changes_an_example_and_properties_of_its_kind_alone() {
    let probe = Probe::of(&shipped()).unwrap();

    assert_eq!(probe.all.len(), 44);
    for probed in &probe.all {
        assert!(!probed.changes.is_empty(), "{}", probed.token);
    }
    assert_eq!(probe.faults(), []);
}

#[test]
fn a_token_that_nothing_reads_is_named() {
    let after = format!("{LAST_SIZE}\n   :spacing-unused 6");
    let shipped = shipped_with(("tokens.scm", LAST_SIZE), &after);

    let probe = Probe::of(&shipped).unwrap();

    assert_eq!(
        probe.faults(),
        [TokenFault::ChangesNothing("spacing-unused".to_owned())]
    );
}

#[test]
fn a_token_used_for_another_kind_is_named_with_an_example_and_the_property() {
    let text_with = |size: &str, color: &str| {
        format!(":size (get sizes :{size})\n      :color (get look :{color})\n      :text-align")
    };
    let beside_the_border = |added: &str| format!("{added}\n     {BORDER_OF_THE_BUTTON}");
    let with_the_background = |before: &str, after: &str| {
        let (before, after) = (
            format!("-background (get look :{before})"),
            format!("-background (get look :{after})"),
        );
        BACKGROUNDS_OF_THE_BUTTON.replace(&before, &after)
    };
    for (before, after, (token, property)) in [
        (
            TEXT_OF_THE_BUTTON,
            text_with("text-small", "color-background-panel"),
            ("color-background-panel", Property::Color),
        ),
        (
            RADIUS_OF_THE_BUTTON,
            RADIUS_OF_THE_BUTTON.replace("color-border-edge", "color-text-primary"),
            ("color-text-primary", Property::Border),
        ),
        (
            BORDER_OF_THE_BUTTON,
            beside_the_border(":background (get look :color-border-edge)"),
            ("color-border-edge", Property::Background),
        ),
        (
            SIZES_OF_THE_BUTTON,
            SIZES_OF_THE_BUTTON.replace("spacing-control", "text-small"),
            ("text-small", Property::Padding),
        ),
        (
            TEXT_OF_THE_BUTTON,
            text_with("size-mark", "color-text-primary"),
            ("size-mark", Property::Size),
        ),
        (
            SIZES_OF_THE_BUTTON,
            SIZES_OF_THE_BUTTON.replace("size-button", "spacing-row"),
            ("spacing-row", Property::Width),
        ),
        (
            BORDER_OF_THE_BUTTON,
            beside_the_border(":gap (get sizes :radius-control)"),
            ("radius-control", Property::Gap),
        ),
        (
            RADIUS_OF_THE_BUTTON,
            RADIUS_OF_THE_BUTTON.replace("radius-control", "spacing-control"),
            ("spacing-control", Property::Radius),
        ),
        (
            SIZES_OF_THE_BUTTON,
            SIZES_OF_THE_BUTTON.replace("size-control", "radius-control"),
            ("radius-control", Property::Height),
        ),
        (
            BACKGROUNDS_OF_THE_BUTTON,
            with_the_background("color-background-hover", "color-text-quiet"),
            ("color-text-quiet", Property::HoverBackground),
        ),
        (
            BACKGROUNDS_OF_THE_BUTTON,
            with_the_background("color-background-hover", "color-border-edge"),
            ("color-border-edge", Property::HoverBackground),
        ),
        (
            BACKGROUNDS_OF_THE_BUTTON,
            with_the_background("color-background-shown", "color-text-primary"),
            ("color-text-primary", Property::PressedBackground),
        ),
        (
            SIZES_OF_THE_BUTTON,
            SIZES_OF_THE_BUTTON.replace("size-control", "spacing-row"),
            ("spacing-row", Property::Height),
        ),
    ] {
        let shipped = shipped_with(("components.scm", before), &after);

        let faults = faults_of_the_token(&shipped, token);

        for appearance in [Appearance::Light, Appearance::Dark] {
            let wanted = changes_the_button(token, appearance, property);
            assert!(faults.contains(&wanted), "{token}: {faults:#?}");
        }
    }
}

#[test]
fn each_side_with_a_border_is_a_property_of_its_own() {
    for (word, property) in [
        (":border-top", Property::BorderTop),
        (":border-bottom", Property::BorderBottom),
        (":border-left", Property::BorderLeft),
        (":border-right", Property::BorderRight),
    ] {
        let border = |token: &str| {
            let after = format!("{word} (get look :{token})\n     {BORDER_OF_THE_BUTTON}");
            shipped_with(("components.scm", BORDER_OF_THE_BUTTON), &after)
        };

        for token in ["color-text-done", "color-background-panel"] {
            let of_another_kind = faults_of_the_token(&border(token), token);
            let wanted = changes_the_button(token, Appearance::Light, property);
            assert!(
                of_another_kind.contains(&wanted),
                "{word}: {of_another_kind:#?}"
            );
        }
        let of_a_border = faults_of_the_token(&border("color-border-edge"), "color-border-edge");
        assert_eq!(of_a_border, [], "{word}");
    }
}

#[test]
fn a_token_used_for_another_kind_in_one_appearance_alone_is_named() {
    for (colors, in_the_appearance) in [
        ("dark-colors", Appearance::Dark),
        ("light-colors", Appearance::Light),
    ] {
        let in_one = format!(
            ":background (if (eq? look {colors})
                      (get look :color-text-quiet)
                      (background-of shown look))"
        );
        let shipped = shipped_with(("components.scm", BACKGROUND_OF_THE_ROW), &in_one);

        let faults = faults_of_the_token(&shipped, "color-text-quiet");

        assert_ne!(faults, [], "{colors}");
        for fault in &faults {
            let TokenFault::ChangesAnotherKind {
                appearance,
                property,
                ..
            } = fault
            else {
                panic!("{fault}");
            };
            assert_eq!(
                (*appearance, *property),
                (in_the_appearance, Property::Background)
            );
        }
    }
}

#[test]
fn a_color_changes_what_it_draws_in_both_appearances() {
    let changes = &probed(&shipped(), "color-text-waiting").changes;

    let properties = changes.iter().map(|change| change.property);
    assert!(
        properties
            .into_iter()
            .all(|property| property == Property::Color)
    );
    assert_eq!(places_of(changes), places_where(shows_that_a_tab_waits));
}

fn changes_with(changed: &str, value: &str) -> Vec<Change> {
    let shipped = shipped();
    let written = WrittenTokens::of(&shipped).unwrap();
    let with_the_value = written.put_into(&shipped, |token| {
        (token.name == changed).then(|| value.to_owned())
    });
    let [before, after] =
        [&shipped, &with_the_value].map(|shipped| BuiltExamples::of(shipped).unwrap());
    changes_between(&before, &after)
}

fn is_a_row_of_the_list(node: &Node) -> bool {
    node.on_double_click.is_some()
}

fn is_a_row_of_a_setting(node: &Node) -> bool {
    node.style.height == Some(Length::Points(46.0)) && !is_a_row_of_the_list(node)
}

fn is_a_line_of_the_list(node: &Node) -> bool {
    node.style.height == Some(Length::Points(32.0)) && node.children.len() > 1
}

fn is_a_row_of_a_folder(node: &Node) -> bool {
    node.style.height == Some(Length::Points(56.0))
}

fn is_a_group_of_settings(node: &Node) -> bool {
    node.kind == NodeKind::Column && node.style.radius > 0.0
}

fn column_of_the_lines(node: &Node) -> Option<usize> {
    if is_a_row_of_the_list(node) {
        node.children.last().copied()
    } else if is_a_row_of_a_setting(node) {
        node.children.first().copied()
    } else if is_a_row_of_a_folder(node) {
        node.children.get(1).copied()
    } else {
        None
    }
}

#[test]
fn a_padding_changes_the_rows_the_lines_and_the_groups_and_no_other_property() {
    let changes = changes_with("spacing-row", "9");

    let mut properties = changes.iter().map(|change| change.property);
    assert!(properties.all(|property| property == Property::Padding));
    let rows_lines_and_groups = places_where(|node| {
        is_a_row_of_the_list(node)
            || is_a_line_of_the_list(node)
            || is_a_row_of_a_setting(node)
            || is_a_group_of_settings(node)
    });
    assert_eq!(places_of(&changes), rows_lines_and_groups);
}

#[test]
fn the_space_between_the_lines_changes_the_gap_in_each_row_and_no_other_property() {
    let changes = changes_with("spacing-lines", "5");

    let mut properties = changes.iter().map(|change| change.property);
    assert!(properties.all(|property| property == Property::Gap));
    let below_the_rows = places_where_in_a_tree(|(tree, number)| {
        let mut nodes = tree.nodes().iter();
        nodes.any(|node| column_of_the_lines(node) == Some(number))
    });
    assert_eq!(places_of(&changes), below_the_rows);
}
