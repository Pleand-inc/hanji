#![cfg(test)]

use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::told::Appearance;

use crate::components::document::{Document, LONG_FOLDER};
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, children_of, color, drawn, order,
    shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (464, 52);
const WORDS: &str = "새 탭이 여기에서 열려요";

struct Row {
    whole: Drawn,
    lines: Drawn,
    texts: Vec<Drawn>,
    beside_the_lines: Drawn,
    value: Drawn,
    arrow: Drawn,
}

fn node_of((name, words): (&str, &str), value: &str) -> String {
    format!("((row-that-opens \"{name}\" \"{words}\" look) \"{value}\" 'choose-new-tab-folder)")
}

fn row(node: &str) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, Appearance::Light);
    let parts = children_of(&drawn);
    let [_, lines, [beside_the_lines, value, arrow], _] = parts.as_slice() else {
        panic!("{drawn:?}");
    };
    Row {
        whole: drawn[0].clone(),
        lines: lines[0].clone(),
        texts: lines[1..].to_vec(),
        beside_the_lines: beside_the_lines.clone(),
        value: value.clone(),
        arrow: arrow.clone(),
    }
}

fn places_of(row: &Row) -> Vec<(f32, f32, f32)> {
    let texts = row.texts.iter().chain([&row.value, &row.arrow]);
    texts
        .map(|text| (text.area.x, text.area.y, text.area.width))
        .collect()
}

fn end_of(drawn: &Drawn) -> f32 {
    drawn.area.x + drawn.area.width
}

#[test]
fn the_whole_row_is_the_target_and_is_read_with_its_value() {
    let row = row(&node_of(("시작 폴더", WORDS), "~/work"));

    assert_eq!(row.whole.area, area((0.0, 0.0), (464.0, 52.0)));
    let node = &row.whole.node;
    assert_eq!(node.on_click, Some(order("choose-new-tab-folder", None)));
    assert_eq!(node.label.as_deref(), Some("시작 폴더, ~/work"));
    assert_near(node.style.radius, 10.0);
    assert_eq!(node.style.background, None);
    assert_eq!(node.style.hover_background, Some(color(0xde_dee4)));
    assert_eq!(node.style.pressed_background, Some(color(0xcf_cfd8)));
}

#[test]
fn the_row_shows_its_lines_its_value_and_an_arrow() {
    let row = row(&node_of(("시작 폴더", WORDS), "~/work"));

    let [name, second_line] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };
    for (drawn, words, size, written) in [
        (name, "시작 폴더", 14.0, 0x1d_1d1f),
        (second_line, WORDS, 12.0, 0x55_555c),
        (&row.value, "~/work", 13.0, 0x55_555c),
        (&row.arrow, "›", 14.0, 0x55_555c),
    ] {
        let text = drawn.text();
        assert_eq!((text.text.as_str(), text.size), (words, size));
        assert_eq!(text.color, Some(color(written)), "{words}");
        assert!(!text.is_bold, "{words}");
    }
    for drawn in [&row.value, &row.arrow] {
        assert_eq!(drawn.text().align, TextAlign::End);
        assert_near(drawn.middle_of_the_height(), 26.0);
    }
    assert_near(row.lines.middle_of_the_height(), 26.0);
}

#[test]
fn the_lines_take_one_half_of_the_row_and_the_value_with_its_arrow_the_other() {
    let row = row(&node_of(("시작 폴더", WORDS), "~/work"));

    assert_eq!((row.lines.area.x, row.lines.area.width), (12.0, 214.0));
    let [name, second_line] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };
    assert_near(second_line.area.y, name.area.y + name.area.height + 2.0);
    let beside = row.beside_the_lines.area;
    assert_eq!((beside.x, beside.width), (238.0, 214.0));
    assert_eq!((row.arrow.area.x, row.arrow.area.width), (438.0, 14.0));
    assert_near(end_of(&row.value), 430.0);
}

#[test]
fn a_text_that_does_not_fit_ends_with_an_ellipsis_and_moves_nothing() {
    let long = "가".repeat(80);
    let short = places_of(&row(&node_of(("시작 폴더", WORDS), "~/work")));

    for (texts, value, cut) in [
        (("시작 폴더", WORDS), LONG_FOLDER, LONG_FOLDER),
        ((long.as_str(), WORDS), "~/work", long.as_str()),
        (("시작 폴더", long.as_str()), "~/work", long.as_str()),
    ] {
        let node = node_of(texts, value);
        let shipped = shipped_with_the_node(&node, PLACE_OF_A_ROW);
        let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);

        assert!(document.ends_with_an_ellipsis(cut), "{texts:?} {value}");
        assert_eq!(places_of(&row(&node)), short, "{texts:?} {value}");
    }
}
