#![cfg(test)]

use hanji_configuration::pipe::told::Button;
use hanji_window::pixel::Pixel;
use hanji_window::presses::{AreaOfADoubleClick, DoubleClick, Press, Presses};

const LONGEST: DoubleClick = DoubleClick {
    milliseconds: 500,
    area: AreaOfADoubleClick {
        width: 4,
        height: 8,
    },
};

const FIRST: Press = Press {
    button: Button::Left,
    pixel: Pixel { x: 100, y: 50 },
    milliseconds: 9_000,
};

fn after(milliseconds: u64) -> Press {
    Press {
        milliseconds: FIRST.milliseconds + milliseconds,
        ..FIRST
    }
}

fn beside(x: i16, y: i16) -> Press {
    Press {
        pixel: Pixel {
            x: FIRST.pixel.x + x,
            y: FIRST.pixel.y + y,
        },
        ..after(10)
    }
}

fn counts<const COUNT: usize>(presses: [Press; COUNT]) -> [u8; COUNT] {
    let mut counted = Presses::default();
    presses.map(|press| counted.count(press, LONGEST))
}

#[test]
fn four_presses_at_one_place_count_one_two_three_and_one() {
    let presses = [0, 400, 800, 1_200, 1_600].map(after);
    assert_eq!(counts(presses), [1, 2, 3, 1, 2]);
}

#[test]
fn a_press_after_more_than_the_time_of_a_double_click_counts_one() {
    assert_eq!(counts([FIRST, after(500)]), [1, 2]);
    assert_eq!(counts([FIRST, after(501)]), [1, 1]);
}

#[test]
fn a_press_a_little_beside_goes_on_and_one_outside_the_area_of_a_double_click_counts_one() {
    for within in [beside(1, 0), beside(-2, 4), beside(2, -4)] {
        assert_eq!(counts([FIRST, within]), [1, 2]);
    }
    for outside in [beside(3, 0), beside(-3, 0), beside(0, 5), beside(0, -5)] {
        assert_eq!(counts([FIRST, outside]), [1, 1]);
    }
}

#[test]
fn a_press_of_another_button_counts_one_and_ends_the_count_of_the_first() {
    let right = Press {
        button: Button::Right,
        ..after(10)
    };
    assert_eq!(counts([FIRST, right, after(20)]), [1, 1, 1]);
}
