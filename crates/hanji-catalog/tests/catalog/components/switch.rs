#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_lisp::Data;

use crate::components::drawn::{Drawn, area, assert_near, children_of, color, drawn};

const ROW_OF_THE_NOTIFICATIONS: &str =
    "(row-of-option setting-of-notifications (put free-notifications :value IS-ON) look)";

fn switch(is_on: &str, appearance: Appearance) -> Vec<Drawn> {
    let node = format!(
        "(row :align :start ((switch-of-setting \"알림\" {is_on} look) (list 'close-settings)))"
    );
    let drawn = drawn(&node, (60, 40), appearance);
    children_of(&drawn)[0].to_vec()
}

fn knob_of(switch: &[Drawn]) -> &Drawn {
    let mut parts = switch.iter();
    parts
        .find(|drawn| drawn.node.style.background == Some(color(0xff_ffff)))
        .unwrap()
}

fn backgrounds_of(switch: &Drawn) -> [Option<Color>; 3] {
    let style = &switch.node.style;
    [
        style.background,
        style.hover_background,
        style.pressed_background,
    ]
}

#[test]
fn a_switch_tells_whether_it_is_on_by_the_place_of_its_knob_its_background_and_its_label() {
    let on = [0x2f_6bdb, 0x22_58c4, 0x8a_8a94];
    let off = [0x8a_8a94, 0x74_747e, 0x2f_6bdb];
    for (is_on, backgrounds, knob_from_the_left, label) in
        [("#t", on, 18.0, "알림, 켬"), ("#f", off, 2.0, "알림, 끔")]
    {
        let switch = switch(is_on, Appearance::Light);

        let whole = &switch[0];
        assert_eq!(whole.area, area((0.0, 0.0), (40.0, 24.0)));
        assert_near(whole.node.style.radius, 12.0);
        assert_eq!(
            backgrounds_of(whole),
            backgrounds.map(|written| Some(color(written))),
            "{label}"
        );
        assert_eq!(whole.node.label.as_deref(), Some(label));
        let knob = knob_of(&switch);
        assert_eq!(knob.area, area((knob_from_the_left, 2.0), (20.0, 20.0)));
        assert_near(knob.node.style.radius, 10.0);
    }
}

#[test]
fn a_switch_has_colours_of_its_own_in_the_dark_appearance() {
    for (is_on, background) in [("#t", 0x33_69cf), ("#f", 0x7c_7c86)] {
        let switch = switch(is_on, Appearance::Dark);

        assert_eq!(
            switch[0].node.style.background,
            Some(color(background)),
            "{is_on}"
        );
        assert_eq!(knob_of(&switch).area.width.to_bits(), 20.0_f32.to_bits());
    }
}

#[test]
fn a_click_on_the_switch_of_a_row_keeps_the_other_value() {
    for (is_on, label) in [(true, "알림, 켬"), (false, "알림, 끔")] {
        let value = if is_on { "#t" } else { "#f" };
        let node = ROW_OF_THE_NOTIFICATIONS.replace("IS-ON", value);

        let drawn = drawn(&node, (464, 52), Appearance::Light);

        let targets = drawn.iter().filter(|drawn| drawn.node.on_click.is_some());
        let clicks =
            targets.map(|target| (target.node.label.clone(), target.node.on_click.clone()));
        let wanted = Order {
            command: "save-setting".to_owned(),
            arguments: vec![
                Data::Symbol(":notifications".to_owned()),
                Data::Boolean(!is_on),
            ],
        };
        assert_eq!(
            clicks.collect::<Vec<_>>(),
            [(Some(label.to_owned()), Some(wanted))]
        );
    }
}
