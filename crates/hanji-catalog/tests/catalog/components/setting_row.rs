#![cfg(test)]

use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order, shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (464, 46);
const CHOICES_OF_THE_NOTIFICATIONS: &str =
    "(controls-of setting-of-notifications free-notifications look)";
const BUTTON_OF_THE_FOLDER: &str = "(controls-of setting-of-folder free-folder look)";
const BUTTONS_OF_THE_SIZE: &str = "(controls-of setting-of-size free-size look)";

struct Row {
    whole: Drawn,
    lines: Drawn,
    name: Drawn,
    words: Drawn,
    controls: Vec<Drawn>,
}

fn node_of((name, words): (&str, &str), controls: &str) -> String {
    format!("((row-of-setting \"{name}\" look) \"{words}\" {controls})")
}

fn row(node: &str) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, Appearance::Light);
    let [whole, lines, name, words, _, below @ ..] = drawn.as_slice() else {
        panic!("{drawn:?}");
    };
    let controls = below.iter().filter(|drawn| drawn.node.on_click.is_some());
    Row {
        whole: whole.clone(),
        lines: lines.clone(),
        name: name.clone(),
        words: words.clone(),
        controls: controls.cloned().collect(),
    }
}

fn areas_of(drawn: &[Drawn]) -> Vec<Area> {
    drawn.iter().map(|drawn| drawn.area).collect()
}

fn labels_of(row: &Row) -> Vec<&str> {
    let controls = row.controls.iter();
    controls
        .map(|control| control.node.label.as_deref().unwrap())
        .collect()
}

#[test]
fn a_row_with_choices_has_its_parts_at_their_places() {
    let row = row(&node_of(("알림", "말"), CHOICES_OF_THE_NOTIFICATIONS));

    assert_eq!(row.whole.area, area((0.0, 0.0), (464.0, 46.0)));
    let borders = row.whole.node.style.borders;
    assert_eq!(borders.bottom, Some(color(0xcf_cfd6)));
    let name = row.name.text();
    assert_eq!((name.text.as_str(), name.size), ("알림", 13.0));
    assert_eq!(name.color, Some(color(0x1d_1d1f)));
    assert_near(row.name.area.x, 6.0);
    assert_eq!(
        areas_of(&row.controls),
        [
            area((366.0, 11.0), (44.0, 24.0)),
            area((414.0, 11.0), (44.0, 24.0)),
        ]
    );
    assert_near(row.lines.area.x + row.lines.area.width, 358.0);
    assert_near(
        row.words.area.y,
        row.name.area.y + row.name.area.height + 2.0,
    );
    assert_near(row.lines.middle_of_the_height(), 23.0);
}

#[test]
fn a_row_with_a_button_shows_its_words_under_the_name_and_the_button_at_the_right() {
    let row = row(&node_of(("새 탭의 폴더", "~/"), BUTTON_OF_THE_FOLDER));

    let words = row.words.text();
    assert_eq!((words.text.as_str(), words.size), ("~/", 12.0));
    assert_eq!(words.color, Some(color(0x55_555c)));
    assert!(row.words.area.y > row.name.area.y);
    assert_eq!(areas_of(&row.controls), [area((414.0, 11.0), (44.0, 24.0))]);
}

#[test]
fn a_row_without_words_has_the_same_places() {
    let [with_words, without_words] =
        ["~/", ""].map(|words| row(&node_of(("새 탭의 폴더", words), BUTTON_OF_THE_FOLDER)));

    assert_eq!(without_words.whole.area, with_words.whole.area);
    assert_eq!(without_words.name.area, with_words.name.area);
    assert_eq!(
        areas_of(&without_words.controls),
        areas_of(&with_words.controls)
    );
    assert_eq!(without_words.words.text().text, "");
}

#[test]
fn a_click_on_the_button_runs_its_command_and_one_on_the_row_none() {
    let row = row(&node_of(("새 탭의 폴더", "~/"), BUTTON_OF_THE_FOLDER));

    let commands = row.controls.iter().map(|drawn| drawn.node.on_click.clone());
    assert_eq!(
        commands.collect::<Vec<_>>(),
        [Some(order("choose-new-tab-folder", None))]
    );
    let whole = &row.whole.node;
    assert_eq!(
        [
            &whole.on_click,
            &whole.on_double_click,
            &whole.on_secondary_click
        ],
        [&None, &None, &None]
    );
}

#[test]
fn a_button_is_read_with_the_name_of_its_row() {
    let of_the_folder = node_of(("새 탭의 폴더", "~/"), BUTTON_OF_THE_FOLDER);
    let of_the_size = node_of(("글자 크기", "14"), BUTTONS_OF_THE_SIZE);

    assert_eq!(labels_of(&row(&of_the_folder)), ["새 탭의 폴더 고르기"]);
    assert_eq!(
        labels_of(&row(&of_the_size)),
        ["글자 크기 작게", "글자 크기 크게"]
    );
    assert_eq!(
        labels_of(&row("((row-of-the-file (view-of '() #f appearance)) look)")),
        ["설정 파일 열기"]
    );
}

#[test]
fn a_line_that_does_not_fit_ends_with_an_ellipsis_and_moves_no_choice() {
    let long = "가".repeat(80);
    let short = row(&node_of(("알림", "말"), CHOICES_OF_THE_NOTIFICATIONS));

    for texts in [(long.as_str(), "말"), ("알림", long.as_str())] {
        let node = node_of(texts, CHOICES_OF_THE_NOTIFICATIONS);
        let shipped = shipped_with_the_node(&node, PLACE_OF_A_ROW);
        let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);

        assert!(document.ends_with_an_ellipsis(&long), "{texts:?}");
        assert_eq!(
            areas_of(&row(&node).controls),
            areas_of(&short.controls),
            "{texts:?}"
        );
    }
}
