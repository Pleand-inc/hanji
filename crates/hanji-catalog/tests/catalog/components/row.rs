#![cfg(test)]

use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order, shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (224, 46);
const WAITS: &str = "(tab-blocked-by :permission)";
const WORKS: &str = "(tab-with-status :working)";

struct Row {
    whole: Drawn,
    mark: Drawn,
    lines: Drawn,
    name: Drawn,
    place_text: Drawn,
}

fn node_of(tab: &str, (name, place_text): (&str, &str), shown: &str) -> String {
    format!("(row-of (tab-with-texts (put {tab} :id 3) \"{name}\" \"{place_text}\") {shown} look)")
}

fn row(node: &str, appearance: Appearance) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, appearance);
    let [whole, mark, lines, name, place_text] = <[Drawn; 5]>::try_from(drawn).unwrap();
    Row {
        whole,
        mark,
        lines,
        name,
        place_text,
    }
}

fn row_not_shown(tab: &str, texts: (&str, &str)) -> Row {
    row(&node_of(tab, texts, "#f"), Appearance::Light)
}

fn assert_shows_its_name_alone(row: &Row, (name, label): (&str, &str)) {
    assert_eq!(row.name.text().text, name, "{label}");
    assert_eq!(row.place_text.text().text, "", "{label}");
    assert_eq!(row.whole.node.label.as_deref(), Some(label));
}

fn areas_in(row: &Row) -> [Area; 5] {
    [
        &row.whole,
        &row.mark,
        &row.lines,
        &row.name,
        &row.place_text,
    ]
    .map(|drawn| drawn.area)
}

fn document_of(node: &str) -> Document {
    let shipped = shipped_with_the_node(node, PLACE_OF_A_ROW);
    Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE])
}

#[test]
fn a_row_of_a_tab_that_waits_has_its_parts_at_their_places() {
    let Row {
        whole,
        mark,
        lines,
        name,
        place_text,
    } = row_not_shown(WAITS, ("결제", "payment"));

    assert_eq!(whole.area, area((0.0, 0.0), (224.0, 46.0)));
    assert_near(whole.node.style.radius, 6.0);
    assert_eq!(
        whole.node.label.as_deref(),
        Some("결제, payment, 허락 필요")
    );
    assert_eq!((mark.text().text.as_str(), mark.area.x), ("◆", 6.0));
    for (line, (words, size, written)) in [
        (&name, ("결제", 13.0, 0x1d_1d1f)),
        (&place_text, ("payment", 12.0, 0x55_555c)),
    ] {
        let text = line.text();
        assert_eq!((text.text.as_str(), text.size), (words, size));
        assert_eq!(text.color, Some(color(written)), "{words}");
        assert_eq!((line.area.x, line.area.width), (28.0, 190.0), "{words}");
    }
    assert_near(place_text.area.y, name.area.y + name.area.height + 2.0);
    for part in [mark, lines] {
        assert_near(part.middle_of_the_height(), 23.0);
    }
}

#[test]
fn a_row_of_a_tab_that_works_rests_or_reported_nothing_shows_no_words_of_it() {
    for (tab, label) in [
        (WORKS, "정산, 작업 중"),
        ("(tab-with-status :idle)", "정산, 쉬는 중"),
        ("plain-tab", "정산"),
    ] {
        let row = row_not_shown(tab, ("정산", ""));

        assert_shows_its_name_alone(&row, ("정산", label));
    }
}

#[test]
fn each_other_state_is_told_by_the_label_and_by_no_words() {
    for (tab, label) in [
        ("(tab-blocked-by :question)", "정산, 답변 필요"),
        ("(tab-blocked-by :auth)", "정산, 로그인 필요"),
        ("(tab-blocked-by #f)", "정산, 확인 필요"),
        ("(tab-with-status :error)", "정산, 오류"),
        ("(tab-with-status :done)", "정산, 완료"),
        ("(tab-with-condition :off)", "정산, 꺼짐"),
        ("(tab-with-condition :ended)", "정산, 끝남"),
    ] {
        let row = row_not_shown(tab, ("정산", ""));

        assert_shows_its_name_alone(&row, ("정산", label));
    }
}

#[test]
fn a_row_without_a_place_text_keeps_the_places_of_one_that_has_it() {
    let [with_one, without_one] =
        ["payment", ""].map(|place_text| row_not_shown(WAITS, ("결제", place_text)));

    assert_eq!(areas_in(&with_one), areas_in(&without_one));
    assert_near(without_one.whole.area.height, 46.0);
    assert_eq!(without_one.place_text.text().text, "");
}

#[test]
fn the_place_text_has_a_regular_weight_also_under_a_bold_name() {
    for (shown, name_is_bold) in [("#t", true), ("#f", false)] {
        let node = node_of("plain-tab", ("결제", "payment"), shown);
        let row = row(&node, Appearance::Light);

        assert_eq!(row.name.text().is_bold, name_is_bold);
        assert!(!row.place_text.text().is_bold, "{shown}");
    }
}

#[test]
fn the_label_holds_the_place_text_before_the_state_of_a_tab_that_has_one() {
    for (tab, label) in [
        ("plain-tab", "정산, settle"),
        (WORKS, "정산, settle, 작업 중"),
    ] {
        let row = row_not_shown(tab, ("정산", "settle"));

        assert_eq!(row.whole.node.label.as_deref(), Some(label));
    }
}

#[test]
fn the_clicks_of_a_row_name_its_tab() {
    let row = row_not_shown("plain-tab", ("정산", "settle"));

    let whole = row.whole.node;
    assert_eq!(whole.on_click, Some(order("select-tab", Some(3))));
    assert_eq!(whole.on_double_click, Some(order("rename-tab", Some(3))));
    assert_eq!(
        whole.on_secondary_click,
        Some(order("open-tab-menu", Some(3)))
    );
    assert_eq!(whole.moves_tab.map(|tab| tab.0), Some(3));
    assert_eq!(row.name.node.name_of().map(|tab| tab.0), Some(3));
}

#[test]
fn the_row_of_the_shown_tab_differs_in_its_background_and_in_the_weight_of_its_name() {
    for (shown, background, under_the_pointer) in
        [("#t", 0x3f_3f46, 0x3f_3f46), ("#f", 0x23_2326, 0x34_343a)]
    {
        let node = node_of("plain-tab", ("정산", "settle"), shown);
        let row = row(&node, Appearance::Dark);

        let style = row.whole.node.style.clone();
        assert_eq!(style.background, Some(color(background)));
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(style.pressed_background, Some(color(0x3f_3f46)));
        assert_eq!(row.name.text().is_bold, shown == "#t");
    }
}

#[test]
fn a_text_that_does_not_fit_moves_nothing_and_ends_with_an_ellipsis_by_itself() {
    let long = "가".repeat(80);
    for (texts, whole) in [
        ((long.as_str(), "payment"), "payment"),
        (("결제", long.as_str()), "결제"),
    ] {
        let with_a_long_text = row_not_shown(WAITS, texts);
        let with_short_texts = row_not_shown(WAITS, ("결제", "payment"));
        let document = document_of(&node_of(WAITS, texts, "#f"));

        assert_eq!(areas_in(&with_a_long_text), areas_in(&with_short_texts));
        assert!(document.ends_with_an_ellipsis(&long), "{whole}");
        assert!(document.shows_whole(whole), "{whole}");
    }
}
