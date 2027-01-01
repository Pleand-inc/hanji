#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::NodeKind;

use crate::components::drawn::{Drawn, KEY_OF_A_NEW_TAB, area, assert_near, color, drawn, order};

const PLACE: (u16, u16) = (184, 32);

fn line(call: &str, is_marked: bool) -> Vec<Drawn> {
    let is_marked = if is_marked { "#t" } else { "#f" };
    drawn(
        &format!("((line-of-list {call}) {is_marked} look)"),
        PLACE,
        Appearance::Light,
    )
}

#[test]
fn the_line_of_a_new_tab_shows_its_sign_its_words_and_its_key() {
    let drawn = line("\"+\" \"새 탭\" 'new-tab", false);
    let [line, sign, words, key] = drawn.as_slice() else {
        panic!("{drawn:?}");
    };

    assert_eq!(line.area, area((0.0, 0.0), (184.0, 32.0)));
    assert_near(line.node.style.radius, 6.0);
    for (text, wanted, size, written) in [
        (sign, "+", 16.0, 0x55_555c),
        (words, "새 탭", 13.0, 0x1d_1d1f),
        (key, KEY_OF_A_NEW_TAB, 12.0, 0x55_555c),
    ] {
        assert_eq!(text.text().text, wanted);
        assert_near(text.text().size, size);
        assert_eq!(text.text().color, Some(color(written)), "{wanted}");
        assert!(!text.text().is_bold, "{wanted}");
        assert_near(text.middle_of_the_height(), 16.0);
    }
    assert_near(sign.area.x, 6.0);
    assert_near(words.area.x, 28.0);
    assert_near(key.area.x + key.area.width, 178.0);
    let style = &line.node.style;
    assert_eq!(style.background, Some(color(0xf3_f3f5)));
    assert_eq!(style.hover_background, Some(color(0xde_dee4)));
    assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
    assert_eq!(line.node.label.as_deref(), Some("새 탭"));
    assert_eq!(line.node.on_click, Some(order("new-tab", None)));
}

#[test]
fn the_marked_line_looks_as_the_shown_row() {
    let drawn = line("\"⚙︎\" \"설정\" 'open-settings", true);

    let style = &drawn[0].node.style;
    for background in [
        style.background,
        style.hover_background,
        style.pressed_background,
    ] {
        assert_eq!(background, Some(color(0xcf_cfd8)));
    }
    assert_eq!(drawn[2].text().text, "설정");
    assert!(drawn[2].text().is_bold);
}

#[test]
fn a_line_whose_command_no_key_runs_ends_with_its_words_at_the_same_place() {
    let with_a_key = line("\"+\" \"새 탭\" 'new-tab", false);
    let without_a_key = line("\"+\" \"새 탭\" 'choose-tab-folder", false);

    let texts = without_a_key
        .iter()
        .filter(|drawn| matches!(drawn.node.kind, NodeKind::Text(_)));
    let told: Vec<String> = texts.map(|drawn| drawn.text().text).collect();
    assert_eq!(told, ["+", "새 탭"]);
    for place in [1, 2] {
        assert_near(without_a_key[place].area.x, with_a_key[place].area.x);
        assert_near(without_a_key[place].area.y, with_a_key[place].area.y);
    }
}
