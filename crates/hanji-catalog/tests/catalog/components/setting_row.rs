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
const SIZE_OF_A_FILE: &str = "(controls-of setting-of-size size-of-a-file look)";
const ROW_OF_THE_CURSOR: &str = "(let ((setting
          (find (lambda (setting) (eq? (get setting :option) :cursor-shape))
                settings-of-the-terminals)))
    (row-of-option setting (option-of setting free-options) look))";

struct Row {
    whole: Drawn,
    lines: Drawn,
    texts: Vec<Drawn>,
    frames: Vec<Drawn>,
    controls: Vec<Drawn>,
}

fn node_of((name, words): (&str, &str), controls: &str) -> String {
    format!("((row-of-setting \"{name}\" look) \"{words}\" {controls})")
}

fn is_a_target(drawn: &Drawn) -> bool {
    drawn.node.on_click.is_some()
}

fn is_a_frame(drawn: &Drawn) -> bool {
    drawn.node.style.borders.around.is_some() && !is_a_target(drawn)
}

fn row(node: &str) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, Appearance::Light);
    let [whole, lines, below @ ..] = drawn.as_slice() else {
        panic!("{drawn:?}");
    };
    let (texts, beside_the_lines) = below.split_at(lines.node.children.len());
    let beside_the_lines = beside_the_lines.iter();
    Row {
        whole: whole.clone(),
        lines: lines.clone(),
        texts: texts.to_vec(),
        frames: beside_the_lines
            .clone()
            .filter(|drawn| is_a_frame(drawn))
            .cloned()
            .collect(),
        controls: beside_the_lines
            .filter(|drawn| is_a_target(drawn))
            .cloned()
            .collect(),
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
    let row = row(&node_of(("알림", ""), CHOICES_OF_THE_NOTIFICATIONS));

    assert_eq!(row.whole.area, area((0.0, 0.0), (464.0, 46.0)));
    let borders = row.whole.node.style.borders;
    assert_eq!((borders.around, borders.bottom), (None, None));
    let [name] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };
    let shown = name.text();
    assert_eq!((shown.text.as_str(), shown.size), ("알림", 13.0));
    assert_eq!(shown.color, Some(color(0x1d_1d1f)));
    assert_near(name.area.x, 6.0);
    assert_near(name.area.x + name.area.width, 358.0);
    assert_near(name.middle_of_the_height(), 23.0);
    assert_eq!(areas_of(&row.frames), [area((366.0, 9.0), (92.0, 28.0))]);
    assert_eq!(
        areas_of(&row.controls),
        [
            area((368.0, 11.0), (44.0, 24.0)),
            area((412.0, 11.0), (44.0, 24.0)),
        ]
    );
}

#[test]
fn the_choices_stand_side_by_side_in_one_frame() {
    let of_the_notifications = node_of(("알림", ""), CHOICES_OF_THE_NOTIFICATIONS);
    for (node, width, from_the_left) in [
        (of_the_notifications.as_str(), 92.0, vec![2.0, 46.0]),
        (ROW_OF_THE_CURSOR, 136.0, vec![2.0, 46.0, 90.0]),
    ] {
        let row = row(node);

        let [frame] = row.frames.as_slice() else {
            panic!("{:?}", row.frames);
        };
        assert_eq!((frame.area.width, frame.area.height), (width, 28.0));
        let style = &frame.node.style;
        assert_eq!((style.radius, style.background), (6.0, None), "{node}");
        assert_eq!(style.borders.around, Some(color(0xcf_cfd6)), "{node}");
        let places = from_the_left.into_iter();
        let wanted = places.map(|points| {
            let corner = (frame.area.x + points, frame.area.y + 2.0);
            area(corner, (44.0, 24.0))
        });
        assert_eq!(
            areas_of(&row.controls),
            wanted.collect::<Vec<_>>(),
            "{node}"
        );
    }
}

#[test]
fn a_row_without_a_choice_holds_no_frame() {
    for (controls, count_of_buttons) in [(BUTTONS_OF_THE_SIZE, 2), (SIZE_OF_A_FILE, 0)] {
        let row = row(&node_of(("글자 크기", "14"), controls));

        assert_eq!(row.frames, [], "{controls}");
        assert_eq!(row.controls.len(), count_of_buttons, "{controls}");
    }
}

#[test]
fn a_row_with_a_button_shows_its_words_under_the_name_and_the_button_at_the_right() {
    let row = row(&node_of(("새 탭의 폴더", "~/"), BUTTON_OF_THE_FOLDER));

    let [name, second_line] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };
    let words = second_line.text();
    assert_eq!((words.text.as_str(), words.size), ("~/", 12.0));
    assert_eq!(words.color, Some(color(0x55_555c)));
    assert_near(second_line.area.y, name.area.y + name.area.height + 2.0);
    assert_near(row.lines.middle_of_the_height(), 23.0);
    assert_eq!(areas_of(&row.controls), [area((402.0, 9.0), (56.0, 28.0))]);
}

#[test]
fn two_buttons_stand_4_points_apart_at_the_right() {
    let row = row(&node_of(("글자 크기", "14"), BUTTONS_OF_THE_SIZE));

    assert_eq!(labels_of(&row), ["글자 크기 작게", "글자 크기 크게"]);
    assert_eq!(
        areas_of(&row.controls),
        [
            area((342.0, 9.0), (56.0, 28.0)),
            area((402.0, 9.0), (56.0, 28.0)),
        ]
    );
}

#[test]
fn a_row_without_words_holds_its_name_alone_in_the_middle_of_its_height() {
    let [with_words, without_words] =
        ["~/", ""].map(|words| row(&node_of(("새 탭의 폴더", words), BUTTON_OF_THE_FOLDER)));

    assert_near(with_words.whole.area.height, 46.0);
    assert_eq!(without_words.whole.area, with_words.whole.area);
    assert_eq!(
        areas_of(&without_words.controls),
        areas_of(&with_words.controls)
    );
    let [name] = without_words.texts.as_slice() else {
        panic!("{:?}", without_words.texts);
    };
    assert_eq!(name.text().text, "새 탭의 폴더");
    for drawn in [name, &without_words.controls[0]] {
        assert_near(drawn.middle_of_the_height(), 23.0);
    }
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

    assert_eq!(labels_of(&row(&of_the_folder)), ["새 탭의 폴더 고르기"]);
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
