#![cfg(test)]

use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order, shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (224, 46);
const WAITS: &str = "(tab-blocked-by :permission)";
const WAITS_FOR_AN_ANSWER: &str = "(tab-blocked-by :question)";
const WAITS_FOR_A_SIGN_IN: &str = "(tab-blocked-by :auth)";
const WAITS_WITHOUT_A_KIND: &str = "(tab-blocked-by #f)";
const FAILED: &str = "(tab-with-status :error)";
const IS_DONE: &str = "(tab-with-status :done)";
const WORKS: &str = "(tab-with-status :working)";

struct Row {
    whole: Drawn,
    mark: Drawn,
    lines: Drawn,
    name: Drawn,
    second_line: Drawn,
}

fn node_of(tab: &str, (name, place_text): (&str, &str), shown: &str) -> String {
    format!("(row-of (tab-with-texts (put {tab} :id 3) \"{name}\" \"{place_text}\") {shown} look)")
}

fn row(node: &str, appearance: Appearance) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, appearance);
    let [whole, mark, lines, name, second_line] = <[Drawn; 5]>::try_from(drawn).unwrap();
    Row {
        whole,
        mark,
        lines,
        name,
        second_line,
    }
}

fn row_not_shown(tab: &str, texts: (&str, &str)) -> Row {
    row(&node_of(tab, texts, "#f"), Appearance::Light)
}

fn assert_shows_and_is_read_with(row: &Row, (texts, label): ([&str; 2], &str)) {
    let shown = [&row.name, &row.second_line].map(|line| line.text().text);
    assert_eq!(shown, texts, "{label}");
    assert_eq!(row.whole.node.label.as_deref(), Some(label));
}

fn without_the_words_of_the_state(row: Row) -> [Drawn; 5] {
    let Row {
        mut whole,
        mut mark,
        lines,
        name,
        mut second_line,
    } = row;
    whole.node.label = None;
    mark.node.label = None;
    let NodeKind::Text(text) = &mut second_line.node.kind else {
        panic!("the second line is no text");
    };
    text.text.clear();
    [whole, mark, lines, name, second_line]
}

fn areas_in(row: &Row) -> [Area; 5] {
    [
        &row.whole,
        &row.mark,
        &row.lines,
        &row.name,
        &row.second_line,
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
        second_line,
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
        (&second_line, ("허락 필요 · payment", 12.0, 0x8a_4300)),
    ] {
        let text = line.text();
        assert_eq!((text.text.as_str(), text.size), (words, size));
        assert_eq!(text.color, Some(color(written)), "{words}");
        assert_eq!((line.area.x, line.area.width), (28.0, 190.0), "{words}");
    }
    assert_near(second_line.area.y, name.area.y + name.area.height + 2.0);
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

        assert_shows_and_is_read_with(&row, (["정산", ""], label));
    }
}

#[test]
fn each_other_state_is_told_by_the_label_and_one_that_asks_by_the_second_line_too() {
    for (tab, second_line, label) in [
        (WAITS_FOR_AN_ANSWER, "답변 필요", "정산, 답변 필요"),
        (WAITS_FOR_A_SIGN_IN, "로그인 필요", "정산, 로그인 필요"),
        (WAITS_WITHOUT_A_KIND, "확인 필요", "정산, 확인 필요"),
        (FAILED, "오류", "정산, 오류"),
        (IS_DONE, "완료", "정산, 완료"),
        ("(tab-with-condition :off)", "", "정산, 꺼짐"),
        ("(tab-with-condition :ended)", "", "정산, 끝남"),
    ] {
        let row = row_not_shown(tab, ("정산", ""));

        assert_shows_and_is_read_with(&row, (["정산", second_line], label));
    }
}

#[test]
fn the_kinds_of_waiting_differ_in_their_words_alone() {
    let without_its_words =
        |tab: &str| without_the_words_of_the_state(row_not_shown(tab, ("정산", "")));
    let for_a_permission = without_its_words(WAITS);

    for tab in [
        WAITS_FOR_AN_ANSWER,
        WAITS_FOR_A_SIGN_IN,
        WAITS_WITHOUT_A_KIND,
    ] {
        assert_eq!(without_its_words(tab), for_a_permission, "{tab}");
    }
}

#[test]
fn the_second_line_has_the_color_of_the_mark_in_a_row_that_asks_and_is_quiet_in_another() {
    for (tab, words, colors) in [
        (WAITS, "허락 필요 · payment", [0x8a_4300, 0xf0_a35c]),
        (FAILED, "오류 · payment", [0xa8_221b, 0xff_8a80]),
        (IS_DONE, "완료 · payment", [0x1b_642a, 0x7f_d08a]),
        (WORKS, "payment", [0x55_555c, 0xad_adb5]),
    ] {
        let appearances = [Appearance::Light, Appearance::Dark].into_iter();
        for (appearance, written) in appearances.zip(colors) {
            let node = node_of(tab, ("결제", "payment"), "#f");

            let second_line = row(&node, appearance).second_line.text();

            assert_eq!((second_line.text.as_str(), second_line.size), (words, 12.0));
            assert_eq!(second_line.color, Some(color(written)), "{words}");
            assert!(!second_line.is_bold, "{words}");
        }
    }
}

#[test]
fn a_row_without_a_place_text_keeps_the_places_of_one_that_has_it() {
    for (tab, second_line) in [(WORKS, ""), (WAITS, "허락 필요")] {
        let [with_one, without_one] =
            ["payment", ""].map(|place_text| row_not_shown(tab, ("결제", place_text)));

        assert_eq!(areas_in(&with_one), areas_in(&without_one), "{tab}");
        assert_near(without_one.whole.area.height, 46.0);
        assert_eq!(without_one.second_line.text().text, second_line);
    }
}

#[test]
fn the_place_text_has_a_regular_weight_also_under_a_bold_name() {
    for (shown, name_is_bold) in [("#t", true), ("#f", false)] {
        let node = node_of("plain-tab", ("결제", "payment"), shown);
        let row = row(&node, Appearance::Light);

        assert_eq!(row.name.text().is_bold, name_is_bold);
        assert!(!row.second_line.text().is_bold, "{shown}");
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
    let long_after_the_words = format!("허락 필요 · {long}");
    for (tab, texts, [cut, whole]) in [
        (
            WAITS,
            (long.as_str(), "payment"),
            [&long, "허락 필요 · payment"],
        ),
        (WORKS, ("결제", &long), [&long, "결제"]),
        (WAITS, ("결제", &long), [&long_after_the_words, "결제"]),
    ] {
        let with_a_long_text = row_not_shown(tab, texts);
        let with_short_texts = row_not_shown(tab, ("결제", "payment"));
        let document = document_of(&node_of(tab, texts, "#f"));

        assert_eq!(areas_in(&with_a_long_text), areas_in(&with_short_texts));
        assert!(document.ends_with_an_ellipsis(cut), "{cut}");
        assert!(document.shows_whole(whole), "{whole}");
    }
}
