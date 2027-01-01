#![cfg(test)]

use hanji_configuration::pipe::picture::TextAlign;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, children_of, color, drawn, order};

fn steps_around(size: &str) -> Vec<Drawn> {
    let node = format!("(row :align :start (steps-of-size \"글자 크기\" \"{size}\" look))");
    let drawn = drawn(&node, (120, 40), Appearance::Light);
    children_of(&drawn)[0].to_vec()
}

fn areas_of(steps: &[Drawn]) -> Vec<Area> {
    let parts = children_of(steps).into_iter();
    parts.map(|part| part[0].area).collect()
}

#[test]
fn a_size_stands_between_the_steps_to_a_smaller_and_to_a_larger_one() {
    let steps = steps_around("14");

    assert_eq!(steps[0].area, area((0.0, 0.0), (92.0, 28.0)));
    assert_eq!(
        areas_of(&steps),
        [
            area((2.0, 2.0), (28.0, 24.0)),
            area((30.0, 2.0), (32.0, 24.0)),
            area((62.0, 2.0), (28.0, 24.0)),
        ]
    );
    let parts = children_of(&steps);
    for (part, (words, size, is_bold)) in
        parts
            .iter()
            .zip([("−", 14.0, false), ("14", 12.0, true), ("+", 14.0, false)])
    {
        let [place, text] = part else {
            panic!("{part:?}");
        };
        let shown = text.text();
        assert_eq!((shown.text.as_str(), shown.size), (words, size));
        assert_eq!((shown.is_bold, shown.align), (is_bold, TextAlign::Center));
        assert_eq!(shown.color, Some(color(0x1d_1d1f)), "{words}");
        assert_eq!(
            (text.area.x, text.area.width),
            (place.area.x, place.area.width)
        );
        assert_near(text.middle_of_the_height(), 14.0);
    }
}

#[test]
fn a_step_is_a_target_with_a_background_under_the_pointer_and_for_a_press() {
    let steps = steps_around("14");

    let parts = children_of(&steps);
    for (part, command, label) in [
        (parts[0], "make-font-smaller", "글자 크기 작게"),
        (parts[2], "make-font-larger", "글자 크기 크게"),
    ] {
        let node = &part[0].node;
        assert_eq!(node.on_click, Some(order(command, None)));
        assert_eq!(node.label.as_deref(), Some(label));
        let style = &node.style;
        assert_near(style.radius, 4.0);
        assert_eq!(style.background, None, "{label}");
        assert_eq!(style.hover_background, Some(color(0xcf_cfd8)), "{label}");
        assert_eq!(style.pressed_background, Some(color(0xff_ffff)), "{label}");
    }
    assert_eq!(parts[1][0].node.on_click, None);
}

#[test]
fn another_size_moves_no_step() {
    let [one_digit, two_digits] = ["6", "72"].map(steps_around);

    assert_eq!(areas_of(&one_digit), areas_of(&two_digits));
}
