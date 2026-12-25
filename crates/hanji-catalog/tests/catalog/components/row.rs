#![cfg(test)]

use hanji_app::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order, shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (224, 30);
const WAITS: &str = "(tab-blocked-by :permission)";

struct Row {
    whole: Drawn,
    mark: Drawn,
    name: Drawn,
    words: Drawn,
}

fn node_of(tab: &str, name: &str, shown: &str) -> String {
    format!("(row-of (put (put {tab} :id 3) :name \"{name}\") {shown} look)")
}

fn row(node: &str, appearance: Appearance) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, appearance);
    let [whole, mark, name, words] = <[Drawn; 4]>::try_from(drawn).unwrap();
    Row {
        whole,
        mark,
        name,
        words,
    }
}

#[test]
fn a_row_of_a_tab_that_waits_has_its_parts_at_their_places() {
    let Row {
        whole,
        mark,
        name,
        words,
    } = row(&node_of(WAITS, "결제", "#f"), Appearance::Light);

    assert_eq!(whole.area, area((0.0, 0.0), (224.0, 30.0)));
    assert_near(whole.node.style.radius, 6.0);
    assert_eq!(whole.node.label.as_deref(), Some("결제, 허락 필요"));
    assert_eq!((mark.text().text.as_str(), mark.area.x), ("◆", 6.0));
    assert_eq!((name.area.x, name.area.width), (28.0, 118.0));
    let text = name.text();
    assert_eq!((text.text.as_str(), text.size), ("결제", 13.0));
    assert_eq!(text.color, Some(color(0x1d_1d1f)));
    assert_eq!((words.area.x, words.area.width), (154.0, 64.0));
    let text = words.text();
    assert_eq!((text.text.as_str(), text.size), ("허락 필요", 12.0));
    assert_eq!(text.color, Some(color(0x8a_4300)));
    for part in [mark, name, words] {
        assert_near(part.middle_of_the_height(), 15.0);
    }
}

#[test]
fn a_row_of_a_tab_without_words_keeps_their_place_empty() {
    for (tab, label) in [
        ("(tab-with-status :working)", "정산, 작업 중"),
        ("(tab-with-status :idle)", "정산, 쉬는 중"),
        ("plain-tab", "정산"),
    ] {
        let row = row(&node_of(tab, "정산", "#f"), Appearance::Light);

        assert_eq!(row.words.text().text, "", "{tab}");
        assert_near(row.words.area.width, 64.0);
        assert_eq!(row.whole.node.label.as_deref(), Some(label), "{tab}");
    }
}

#[test]
fn the_clicks_of_a_row_name_its_tab() {
    let row = row(&node_of("plain-tab", "정산", "#f"), Appearance::Light);

    let clicked = row.whole.node.on_click;
    let clicked_twice = row.whole.node.on_double_click;
    assert_eq!(clicked, Some(order("select-tab", Some(3))));
    assert_eq!(clicked_twice, Some(order("rename-tab", Some(3))));
    assert_eq!(row.name.node.name_of().map(|tab| tab.0), Some(3));
}

#[test]
fn the_row_of_the_shown_tab_differs_in_its_background_and_in_the_weight_of_its_name() {
    for (shown, background, under_the_pointer) in
        [("#t", 0x3f_3f46, 0x3f_3f46), ("#f", 0x23_2326, 0x2e_2e33)]
    {
        let row = row(&node_of("plain-tab", "정산", shown), Appearance::Dark);

        let style = row.whole.node.style.clone();
        assert_eq!(style.background, Some(color(background)));
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(row.name.text().is_bold, shown == "#t");
    }
}

#[test]
fn a_name_that_does_not_fit_moves_nothing_and_ends_with_an_ellipsis() {
    let long_name = "가".repeat(80);
    let long = node_of(WAITS, &long_name, "#f");
    let [with_the_long, with_the_short] = [long.clone(), node_of(WAITS, "결제", "#f")]
        .map(|node| drawn(&node, PLACE_OF_A_ROW, Appearance::Light))
        .map(|drawn| drawn.iter().map(|drawn| drawn.area).collect::<Vec<_>>());

    assert_eq!(with_the_long, with_the_short);
    let shipped = shipped_with_the_node(&long, PLACE_OF_A_ROW);
    let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);
    assert!(document.ends_with_an_ellipsis(&long_name));
}
