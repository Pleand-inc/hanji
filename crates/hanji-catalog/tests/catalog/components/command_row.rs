#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;

use crate::components::document::Document;
use crate::components::drawn::{
    Drawn, KEY_OF_A_NEW_TAB, NAME_OF_THE_EXAMPLE, area, assert_near, color, drawn, order,
    shipped_with_the_node,
};

const PLACE: (u16, u16) = (552, 36);
const LETTERS_OF_THE_LONGEST_TITLE: usize = 80;
const LEAST_WIDTH_OF_THE_LONGEST_TITLE: f32 = 800.0;

fn row_of((name, title): (&str, &str), is_chosen: &str) -> String {
    format!("(row-of-command (table :name '{name} :title \"{title}\" :chosen {is_chosen}) look)")
}

fn built(command: (&str, &str), is_chosen: &str) -> [Drawn; 3] {
    let drawn = drawn(&row_of(command, is_chosen), PLACE, Appearance::Light);
    <[Drawn; 3]>::try_from(drawn).unwrap()
}

#[test]
fn a_row_shows_its_title_at_the_left_edge_and_its_key_at_the_right_one() {
    let [row, title, key] = built(("new-tab", "새 탭"), "#f");

    assert_eq!(row.area, area((0.0, 0.0), (552.0, 36.0)));
    assert_near(row.node.style.radius, 6.0);
    let shown = [&title, &key].map(|drawn| {
        let text = drawn.text();
        (text.text, text.size, text.color, text.is_bold)
    });
    assert_eq!(
        shown,
        [
            ("새 탭".to_owned(), 13.0, Some(color(0x1d_1d1f)), false),
            (
                KEY_OF_A_NEW_TAB.to_owned(),
                12.0,
                Some(color(0x55_555c)),
                false
            ),
        ]
    );
    assert_eq!((title.area.x, title.area.width), (8.0, 352.0));
    assert_eq!((key.area.x, key.area.width), (368.0, 176.0));
    for text in [&title, &key] {
        assert_near(text.middle_of_the_height(), 18.0);
    }
}

#[test]
fn a_row_runs_its_command_and_has_a_background_under_the_pointer_alone() {
    let [row, ..] = built(("new-tab", "새 탭"), "#f");

    let style = &row.node.style;
    assert_eq!(style.background, None);
    assert_eq!(style.hover_background, Some(color(0xde_dee4)));
    assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
    assert_eq!(row.node.label.as_deref(), Some("새 탭"));
    assert_eq!(row.node.on_click, Some(order("new-tab", None)));
}

#[test]
fn the_chosen_row_has_its_background_always_and_a_bold_title() {
    let [row, title, key] = built(("new-tab", "새 탭"), "#t");

    let style = &row.node.style;
    let backgrounds = [
        style.background,
        style.hover_background,
        style.pressed_background,
    ];
    assert_eq!(backgrounds, [Some(color(0xcf_cfd8)); 3]);
    assert!(title.text().is_bold);
    assert!(!key.text().is_bold);
    assert_eq!(row.node.label.as_deref(), Some("새 탭, 고름"));
}

#[test]
fn a_command_without_a_key_shows_none_and_a_long_title_is_cut_before_the_key() {
    let long = "가".repeat(LETTERS_OF_THE_LONGEST_TITLE);
    let [_, title, key] = built(("make-font-larger", "글자 크게"), "#f");
    let [_, long_title, its_key] = built(("new-tab", &long), "#f");

    assert_eq!(key.text().text, "");
    assert_eq!(its_key.text().text, KEY_OF_A_NEW_TAB);
    assert_eq!(title.area, long_title.area);
    assert_eq!(
        key.area.x.total_cmp(&its_key.area.x),
        std::cmp::Ordering::Equal
    );
    let node = shipped_with_the_node(&row_of(("new-tab", &long), "#f"), PLACE);
    let document = Document::drawn_with(&node, &[NAME_OF_THE_EXAMPLE]);
    assert!(document.cuts_with_an_ellipsis((&long, LEAST_WIDTH_OF_THE_LONGEST_TITLE)));
}
