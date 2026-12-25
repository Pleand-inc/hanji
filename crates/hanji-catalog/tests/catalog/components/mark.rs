#![cfg(test)]

use hanji_app::configuration::tree::NodeKind;
use hanji_app::pipe::told::Appearance;

use crate::components::drawn::{Drawn, assert_near, color, drawn};

const WIDTH_OF_ITS_PLACE: f32 = 14.0;

fn mark_of(state: &str, name: &str) -> Drawn {
    let node = format!("(row (mark-of {state} \"{name}\" look))");
    let mut drawn = drawn(&node, (100, 30), Appearance::Light);
    assert_eq!(drawn.len(), 2);
    drawn.pop().unwrap()
}

#[test]
fn a_mark_shows_the_sign_of_its_state_in_its_color() {
    for (state, sign, written) in [
        (":blocked", "◆", 0x8a_4300),
        (":error", "✕", 0xb3_261e),
        (":done", "✓", 0x1b_642a),
        (":idle", "○", 0x55_555c),
    ] {
        let mark = mark_of(state, "이름");

        let text = mark.text();
        assert_eq!((text.text.as_str(), text.size), (sign, 12.0), "{state}");
        assert_eq!(text.color, Some(color(written)), "{state}");
        assert_near(mark.area.width, WIDTH_OF_ITS_PLACE);
    }
}

#[test]
fn the_mark_of_work_is_a_turning_sign_of_the_same_size() {
    let mark = mark_of(":working", "작업 중");

    let turning = NodeKind::TurningSign {
        size: 12.0,
        color: Some(color(0x55_555c)),
    };
    assert_eq!(mark.node.kind, turning);
    assert_near(mark.area.width, WIDTH_OF_ITS_PLACE);
}

#[test]
fn a_state_without_a_sign_keeps_the_place_of_the_mark() {
    for state in [":unreported", ":off", ":ended"] {
        let mark = mark_of(state, "");

        assert_eq!(mark.text().text, "", "{state}");
        assert_near(mark.area.width, WIDTH_OF_ITS_PLACE);
    }
}

#[test]
fn a_mark_is_read_with_its_name_and_is_no_target() {
    for state in [":working", ":idle"] {
        let node = mark_of(state, "작업 중").node;

        assert_eq!(node.label.as_deref(), Some("작업 중"), "{state}");
        assert_eq!((node.on_click, node.on_double_click), (None, None));
    }
}
