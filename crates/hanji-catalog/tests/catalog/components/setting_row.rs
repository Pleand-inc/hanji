#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, NAME_OF_THE_EXAMPLE, area, assert_near, children_of, color, drawn, order,
    shipped_with_the_node,
};

const PLACE_OF_A_ROW: (u16, u16) = (464, 52);
const SWITCH: &str = "(list ((switch-of-setting \"알림\" #t look) (list 'close-settings)))";
const STEPS: &str = "(list (steps-of-size \"글자 크기\" \"14\" look))";
const CHOICES_OF_THE_TABS: &str =
    "(list (choices-for setting-of-the-tabs-that-are-off free-tabs-that-are-off look))";
const CHOICES_OF_THE_CURSOR: &str = "(let ((setting
          (find (lambda (setting) (eq? (get setting :option) :cursor-shape))
                settings-of-the-look)))
    (list (choices-for setting (option-of setting free-options) look)))";

struct Row {
    whole: Drawn,
    lines: Drawn,
    texts: Vec<Drawn>,
    control: Drawn,
}

fn node_of((name, words): (&str, &str), controls: &str) -> String {
    format!("((row-of-setting \"{name}\" \"{words}\" look) {controls})")
}

fn row(node: &str) -> Row {
    let drawn = drawn(node, PLACE_OF_A_ROW, Appearance::Light);
    let parts = children_of(&drawn);
    let [_, lines, control, _] = parts.as_slice() else {
        panic!("{drawn:?}");
    };
    Row {
        whole: drawn[0].clone(),
        lines: lines[0].clone(),
        texts: lines[1..].to_vec(),
        control: control[0].clone(),
    }
}

fn end_of(drawn: &Drawn) -> f32 {
    drawn.area.x + drawn.area.width
}

#[test]
fn a_row_shows_its_name_at_the_left_and_its_control_at_the_right() {
    for (name, controls, width) in [
        ("커서 모양", CHOICES_OF_THE_CURSOR, 136.0),
        ("글자 크기", STEPS, 92.0),
        ("알림", SWITCH, 40.0),
    ] {
        let row = row(&node_of((name, ""), controls));

        assert_eq!(row.whole.area, area((0.0, 0.0), (464.0, 52.0)));
        let borders = row.whole.node.style.borders;
        assert_eq!((borders.around, borders.bottom), (None, None));
        let [shown] = row.texts.as_slice() else {
            panic!("{:?}", row.texts);
        };
        let text = shown.text();
        assert_eq!((text.text.as_str(), text.size), (name, 14.0));
        assert_eq!(text.color, Some(color(0x1d_1d1f)));
        assert_near(shown.area.x, 12.0);
        assert_near(row.control.area.width, width);
        assert_near(end_of(&row.control), 452.0);
        assert_near(end_of(shown), row.control.area.x - 12.0);
        for drawn in [shown, &row.control] {
            assert_near(drawn.middle_of_the_height(), 26.0);
        }
    }
}

#[test]
fn a_second_line_stands_2_points_under_the_name() {
    let row = row(&node_of(
        ("꺼진 탭", "hanji를 다시 켰을 때"),
        CHOICES_OF_THE_TABS,
    ));

    let [name, second_line] = row.texts.as_slice() else {
        panic!("{:?}", row.texts);
    };
    let words = second_line.text();
    assert_eq!(
        (words.text.as_str(), words.size),
        ("hanji를 다시 켰을 때", 12.0)
    );
    assert_eq!(words.color, Some(color(0x55_555c)));
    assert_near(second_line.area.y, name.area.y + name.area.height + 2.0);
    for drawn in [&row.lines, &row.control] {
        assert_near(drawn.middle_of_the_height(), 26.0);
    }
}

#[test]
fn a_row_without_words_holds_its_name_alone_in_the_middle_of_its_height() {
    let words = "시스템 설정의 알림에서 hanji를 켜 주세요";
    let [with_words, without_words] =
        [words, ""].map(|words| row(&node_of(("알림", words), SWITCH)));

    assert_eq!(without_words.whole.area, with_words.whole.area);
    assert_eq!(without_words.control.area, with_words.control.area);
    assert_eq!(with_words.texts.len(), 2);
    let [name] = without_words.texts.as_slice() else {
        panic!("{:?}", without_words.texts);
    };
    for drawn in [name, &without_words.control] {
        assert_near(drawn.middle_of_the_height(), 26.0);
    }
}

#[test]
fn a_click_runs_the_command_of_the_control_and_one_on_the_row_none() {
    let row = row(&node_of(("알림", ""), SWITCH));

    assert_eq!(
        row.control.node.on_click,
        Some(order("close-settings", None))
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
fn a_line_that_does_not_fit_ends_with_an_ellipsis_and_moves_no_control() {
    let long = "가".repeat(80);
    let short = row(&node_of(("알림", "말"), SWITCH));

    for texts in [(long.as_str(), "말"), ("알림", long.as_str())] {
        let node = node_of(texts, SWITCH);
        let shipped = shipped_with_the_node(&node, PLACE_OF_A_ROW);
        let document = Document::drawn_with(&shipped, &[NAME_OF_THE_EXAMPLE]);

        assert!(document.ends_with_an_ellipsis(&long), "{texts:?}");
        assert_eq!(row(&node).control.area, short.control.area, "{texts:?}");
    }
}
