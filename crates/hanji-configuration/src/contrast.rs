use crate::pipe::shape::Color;

pub const LEAST_CONTRAST_OF_A_TEXT: f64 = 4.5;

const WEIGHTS_OF_RED_GREEN_AND_BLUE: [f64; 3] = [0.2126, 0.7152, 0.0722];
const LIGHT_ADDED_TO_BOTH: f64 = 0.05;
const LARGEST_LINEAR_VALUE: f64 = 0.04045;

fn light_of_a_part(part: u8) -> f64 {
    let value = f64::from(part) / f64::from(u8::MAX);
    if value <= LARGEST_LINEAR_VALUE {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn light_of(color: Color) -> f64 {
    let parts = [color.red, color.green, color.blue].map(light_of_a_part);
    let weighed = parts.iter().zip(WEIGHTS_OF_RED_GREEN_AND_BLUE);
    weighed.map(|(light, weight)| light * weight).sum()
}

#[must_use]
pub fn contrast_of(one: Color, other: Color) -> f64 {
    let [one, other] = [one, other].map(|color| light_of(color) + LIGHT_ADDED_TO_BOTH);
    one.max(other) / one.min(other)
}
