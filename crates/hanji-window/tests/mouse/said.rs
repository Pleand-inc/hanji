#![cfg(test)]

use hanji_configuration::pipe::frame::Incoming;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{
    Button, Modifier, Modifiers, Mouse, MousePhase, Told, Wheel, WheelUnit,
};
use hanji_window::said::Said;

const POINT: Point = Point { x: -3.5, y: 40.0 };

fn told_by(said: &Said) -> Told {
    let mut incoming = Incoming::default();
    incoming.add(&said.message().unwrap());
    Told::read(&incoming.message().unwrap().unwrap()).unwrap()
}

#[test]
fn the_app_reads_what_a_button_does_in_each_phase() {
    let phases = [
        MousePhase::Press,
        MousePhase::Release,
        MousePhase::Drag,
        MousePhase::Motion,
        MousePhase::PressThatActivates,
    ];
    for phase in phases {
        let mouse = Mouse {
            phase,
            button: Button::Left,
            clicks: 2,
            modifiers: Modifiers::of(&[Modifier::Shift]),
            point: POINT,
            milliseconds: 0x0102_0304_0506_0708,
        };
        assert_eq!(told_by(&Said::Mouse(mouse)), Told::Mouse(mouse));
    }
}

#[test]
fn the_app_reads_each_button() {
    for button in [
        Button::Left,
        Button::Right,
        Button::Middle,
        Button::Other(4),
    ] {
        let mouse = Mouse {
            phase: MousePhase::Press,
            button,
            clicks: 1,
            modifiers: Modifiers::default(),
            point: POINT,
            milliseconds: 1,
        };
        assert_eq!(told_by(&Said::Mouse(mouse)), Told::Mouse(mouse));
    }
}

#[test]
fn the_app_reads_a_turn_of_the_wheel_and_a_pointer_that_left() {
    for unit in [WheelUnit::Lines, WheelUnit::Points] {
        let wheel = Wheel {
            point: POINT,
            modifiers: Modifiers::of(&[Modifier::Command]),
            right: 0.5,
            down: -1.5,
            unit,
        };
        assert_eq!(told_by(&Said::Wheel(wheel)), Told::Wheel(wheel));
    }
    assert_eq!(told_by(&Said::ThePointerLeft), Told::ThePointerLeft);
}
