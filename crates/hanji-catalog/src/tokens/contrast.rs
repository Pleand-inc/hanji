use hanji_configuration::pipe::shape::Color;

use crate::appearances::APPEARANCES;
use crate::catalogue::Catalogue;
use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::written::WrittenTokens;

const LEAST_CONTRAST: f64 = 4.5;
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

#[must_use]
pub fn faults_of(catalogue: &Catalogue, written: &WrittenTokens) -> Vec<TokenFault> {
    let names = written.names().into_iter();
    let mut faults = Vec::new();
    for token in names.filter(|name| Kind::of(name) == Some(Kind::TextColor)) {
        for background in catalogue.backgrounds_named_by(&token) {
            for appearance in APPEARANCES {
                let color = |name: &str| written.color(name, appearance);
                let (Some(text), Some(ground)) = (color(&token), color(background)) else {
                    continue;
                };
                let ratio = contrast_of(text, ground);
                if ratio < LEAST_CONTRAST {
                    faults.push(TokenFault::HardToRead {
                        token: token.clone(),
                        background: background.clone(),
                        appearance,
                        ratio,
                    });
                }
            }
        }
    }
    faults
}
