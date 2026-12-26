#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, color, drawn};

const HEIGHT: u16 = 32;
const NARROWEST_TERMINAL: u16 = 240;
const POINTS_OF_THE_LONGEST_COUNT: f32 = 82.82;
const SECOND_OF_THREE: &str = ":count 3 :place 2 :more #f";

fn bar(width: u16, (text, count): (&str, &str)) -> [Drawn; 4] {
    let bar = format!("(find-bar-of (view-of '() #f appearance) (table :text \"{text}\" {count}))");
    let drawn = drawn(&bar, (width, HEIGHT), Appearance::Light);
    <[Drawn; 4]>::try_from(drawn).unwrap()
}

#[test]
fn the_bar_shows_the_word_in_a_box_and_the_count_at_its_right_edge() {
    let [bar, field_box, word, count] = bar(480, ("error", SECOND_OF_THREE));

    assert_eq!(bar.area, area((0.0, 0.0), (480.0, 32.0)));
    assert_eq!(bar.node.style.background, Some(color(0xf3_f3f5)));
    assert_eq!(bar.node.style.borders.around, Some(color(0xcf_cfd6)));
    assert_eq!(field_box.node.style.background, Some(color(0xdc_dce2)));
    assert_near(field_box.node.style.radius, 6.0);
    let shown = [&word, &count].map(|drawn| {
        let text = drawn.text();
        (text.text, text.size, text.color)
    });
    assert_eq!(
        shown,
        [
            ("error".to_owned(), 12.0, Some(color(0x1d_1d1f))),
            ("2/3".to_owned(), 12.0, Some(color(0x55_555c))),
        ]
    );
    assert_near(count.area.x + count.area.width, 476.0);
}

#[test]
fn the_box_takes_three_parts_of_the_width_and_the_count_two() {
    let [_, field_box, word, count] = bar(476, ("error", SECOND_OF_THREE));

    assert_eq!(field_box.area, area((4.0, 4.0), (276.0, 24.0)));
    assert_eq!((word.area.x, word.area.width), (8.0, 268.0));
    assert_eq!((count.area.x, count.area.width), (288.0, 184.0));
}

#[test]
fn the_box_and_the_count_are_centred_in_the_height_of_the_bar() {
    let [_, field_box, _, count] = bar(480, ("error", SECOND_OF_THREE));

    for drawn in [field_box, count] {
        assert_near(drawn.area.y + drawn.area.height / 2.0, 16.0);
    }
}

#[test]
fn a_long_text_leaves_the_shares_of_the_box_and_of_the_count() {
    let [_, field_box, _, count] = bar(476, (&"e".repeat(200), SECOND_OF_THREE));

    assert_near(field_box.area.width, 276.0);
    assert_near(count.area.width, 184.0);
}

#[test]
fn the_longest_count_has_room_beside_the_narrowest_terminal() {
    let [.., count] = bar(
        NARROWEST_TERMINAL,
        ("e", ":count 10000 :place 10000 :more #t"),
    );

    assert_eq!(count.text().text, "10000/10000+");
    assert!(count.area.width > POINTS_OF_THE_LONGEST_COUNT);
}

#[test]
fn the_count_shows_the_place_the_number_and_whether_there_are_more() {
    for (text, count, wanted) in [
        ("", ":count #f :place #f :more #f", ""),
        ("e", ":count #f :place #f :more #f", ""),
        ("e", ":count 0 :place #f :more #f", "없음"),
        ("e", ":count 3 :place 1 :more #f", "1/3"),
        ("e", ":count 10000 :place 1 :more #t", "1/10000+"),
    ] {
        let [.., shown] = bar(480, (text, count));

        assert_eq!(shown.text().text, wanted, "{text} {count}");
    }
}

#[test]
fn a_longer_count_leaves_the_box_at_its_place() {
    let [_, beside_a_short_count, ..] = bar(480, ("e", ":count 3 :place 1 :more #f"));
    let [_, beside_a_long_count, ..] = bar(480, ("e", ":count 10000 :place 9999 :more #t"));

    assert_eq!(beside_a_short_count.area, beside_a_long_count.area);
}

#[test]
fn the_field_has_a_name_and_no_node_of_the_bar_a_command() {
    let nodes = bar(480, ("error", SECOND_OF_THREE)).map(|drawn| drawn.node);

    let [_, _, field, _] = &nodes;
    assert!(field.is_the_find_field());
    assert_eq!(field.label.as_deref(), Some("찾을 글"));
    for node in &nodes {
        let commands = [&node.on_click, &node.on_double_click];
        assert_eq!(commands, [&None, &None]);
        assert_eq!(node.on_secondary_click, None);
    }
}
