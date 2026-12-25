#![cfg(test)]

use std::collections::BTreeSet;

use hanji_app::configuration::layout::NodePlace;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::shipped::Shipped;
use hanji_app::configuration::tree::{Node, NodeKind};
use hanji_app::pipe::told::Appearance;
use hanji_catalog::examples::BuiltExamples;
use hanji_catalog::property::Property;
use hanji_catalog::tokens::fault::TokenFault;
use hanji_catalog::tokens::probe::{Change, Probe, Probed, changes_between};
use hanji_catalog::tokens::written::WrittenTokens;

use crate::world::{shipped, shipped_with};

const LAST_SIZE: &str = ":radius-control 6";
const CLICK_OF_THE_BUTTON: &str = ":on-click (list command)";
const HEIGHT_OF_THE_BUTTON: &str = ":height (get sizes :size-control)";
const PADDING_OF_THE_BUTTON: &str = ":padding (get sizes :spacing-control)";
const RADIUS_OF_THE_BUTTON: &str = ":radius (get sizes :radius-control)\n   :align :center\n   \
                                    :hover-background (get look :color-background-hover)";
const TEXT_OF_THE_BUTTON: &str =
    ":size (get sizes :text-small)\n    :color (get look :color-text-primary)\n    words";
const BACKGROUND_OF_THE_ROW: &str = ":background (background-of shown look)";
const WHAT_SHOWS_THAT_A_TAB_WAITS: [&str; 5] =
    ["◆", "허락 필요", "답변 필요", "로그인 필요", "확인 필요"];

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

fn places_where(is_wanted: impl Fn(&Node) -> bool) -> BTreeSet<PlaceInAnExample> {
    let examples = BuiltExamples::of(&shipped()).unwrap();
    let mut places = BTreeSet::new();
    for built in &examples.all {
        for part in PartName::ALL {
            let nodes = built.plan.tree(part).map(|tree| tree.nodes().iter());
            for (number, node) in nodes.into_iter().flatten().enumerate() {
                if is_wanted(node) {
                    let node = NodePlace { part, number };
                    places.insert(place_in((&built.name, built.appearance), node));
                }
            }
        }
    }
    places
}

fn shows_that_a_tab_waits(node: &Node) -> bool {
    if let NodeKind::Text(text) = &node.kind {
        WHAT_SHOWS_THAT_A_TAB_WAITS.contains(&text.text.as_str())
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

    assert_eq!(probe.all.len(), 25);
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
        format!(":size (get sizes :{size})\n    :color (get look :{color})\n    words")
    };
    let before_the_click = |added: &str| format!("{added}\n   {CLICK_OF_THE_BUTTON}");
    for (before, after, (token, property)) in [
        (
            TEXT_OF_THE_BUTTON,
            text_with("text-small", "color-background-panel"),
            ("color-background-panel", Property::Color),
        ),
        (
            CLICK_OF_THE_BUTTON,
            before_the_click(":border (get look :color-text-primary)"),
            ("color-text-primary", Property::Border),
        ),
        (
            CLICK_OF_THE_BUTTON,
            before_the_click(":background (get look :color-border-edge)"),
            ("color-border-edge", Property::Background),
        ),
        (
            PADDING_OF_THE_BUTTON,
            ":padding (get sizes :text-small)".to_owned(),
            ("text-small", Property::Padding),
        ),
        (
            TEXT_OF_THE_BUTTON,
            text_with("size-mark", "color-text-primary"),
            ("size-mark", Property::Size),
        ),
        (
            ":width (get sizes :size-button)",
            ":width (get sizes :spacing-row)".to_owned(),
            ("spacing-row", Property::Width),
        ),
        (
            CLICK_OF_THE_BUTTON,
            before_the_click(":gap (get sizes :radius-control)"),
            ("radius-control", Property::Gap),
        ),
        (
            RADIUS_OF_THE_BUTTON,
            RADIUS_OF_THE_BUTTON.replace("radius-control", "spacing-control"),
            ("spacing-control", Property::Radius),
        ),
        (
            HEIGHT_OF_THE_BUTTON,
            ":height (get sizes :radius-control)".to_owned(),
            ("radius-control", Property::Height),
        ),
        (
            ":hover-background (get look :color-background-hover)",
            ":hover-background (get look :color-text-quiet)".to_owned(),
            ("color-text-quiet", Property::HoverBackground),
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
            let after = format!("{word} (get look :{token})\n   {CLICK_OF_THE_BUTTON}");
            shipped_with(("components.scm", CLICK_OF_THE_BUTTON), &after)
        };

        let of_a_text = faults_of_the_token(&border("color-text-done"), "color-text-done");
        let of_a_border = faults_of_the_token(&border("color-border-edge"), "color-border-edge");

        let wanted = changes_the_button("color-text-done", Appearance::Light, property);
        assert!(of_a_text.contains(&wanted), "{word}: {of_a_text:#?}");
        assert_eq!(of_a_border, [], "{word}");
    }
}

#[test]
fn a_token_used_for_another_kind_in_the_dark_appearance_alone_is_named() {
    let in_the_dark = ":background (if (eq? look dark-colors)
                      (get look :color-text-quiet)
                      (background-of shown look))";
    let shipped = shipped_with(("components.scm", BACKGROUND_OF_THE_ROW), in_the_dark);

    let faults = faults_of_the_token(&shipped, "color-text-quiet");

    assert_ne!(faults, []);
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
            (Appearance::Dark, Property::Background)
        );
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

#[test]
fn a_padding_changes_the_rows_and_no_other_property() {
    let shipped = shipped();
    let written = WrittenTokens::of(&shipped).unwrap();
    let with_nine = written.put_into(&shipped, |token| {
        (token.name == "spacing-row").then(|| "9".to_owned())
    });
    let [before, after] = [&shipped, &with_nine].map(|shipped| BuiltExamples::of(shipped).unwrap());

    let changes = changes_between(&before, &after);

    let mut properties = changes.iter().map(|change| change.property);
    assert!(properties.all(|property| property == Property::Padding));
    let is_a_row = |node: &Node| node.on_double_click.is_some();
    assert_eq!(places_of(&changes), places_where(is_a_row));
}
