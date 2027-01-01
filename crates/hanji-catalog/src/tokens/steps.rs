use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::told::Appearance;

use crate::appearances::APPEARANCES;
use crate::tokens::fault::TokenFault;
use crate::tokens::written::WrittenTokens;

const PANEL: &str = "color-background-panel";
const PAGE: &str = "color-background-page";
const RAISED: &str = "color-background-raised";
const HOVER: &str = "color-background-hover";
const SHOWN: &str = "color-background-shown";
const ACCENT: &str = "color-background-accent";
const ACCENT_HOVER: &str = "color-background-accent-hover";
const ACCENT_PRESSED: &str = "color-background-accent-pressed";
const TRACK: &str = "color-background-track";
const THUMB: &str = "color-background-thumb";
const OFF: &str = "color-background-off";
const OFF_HOVER: &str = "color-background-off-hover";
const KNOB: &str = "color-background-knob";
const LINE_OF_THE_CHOSEN: &str = "color-border-accent";

const LEAST_CONTRAST_OF_A_BACKGROUND: f64 = 1.15;
const LEAST_CONTRAST_OF_A_SHAPE: f64 = 3.0;
const BACKGROUNDS_WITH_WHAT_IS_AROUND: [[&str; 2]; 13] = [
    [HOVER, PANEL],
    [HOVER, RAISED],
    [HOVER, PAGE],
    [SHOWN, PANEL],
    [SHOWN, RAISED],
    [SHOWN, PAGE],
    [SHOWN, HOVER],
    [ACCENT_HOVER, ACCENT],
    [ACCENT_PRESSED, ACCENT],
    [ACCENT_PRESSED, ACCENT_HOVER],
    [SHOWN, TRACK],
    [THUMB, TRACK],
    [OFF_HOVER, OFF],
];
const SHAPES_WITH_WHAT_IS_AROUND: [[&str; 2]; 10] = [
    [LINE_OF_THE_CHOSEN, RAISED],
    [LINE_OF_THE_CHOSEN, PAGE],
    [LINE_OF_THE_CHOSEN, TRACK],
    [LINE_OF_THE_CHOSEN, THUMB],
    [ACCENT, RAISED],
    [OFF, RAISED],
    [KNOB, ACCENT],
    [KNOB, ACCENT_HOVER],
    [KNOB, OFF],
    [KNOB, OFF_HOVER],
];

fn ratio_between(
    [one, other]: [&str; 2],
    (written, appearance): (&WrittenTokens, Appearance),
) -> Option<f64> {
    let one = written.color(one, appearance)?;
    let other = written.color(other, appearance)?;
    Some(contrast_of(one, other))
}

fn faint_ones(written: &WrittenTokens, appearance: Appearance) -> Vec<TokenFault> {
    let backgrounds =
        BACKGROUNDS_WITH_WHAT_IS_AROUND.map(|pair| (pair, LEAST_CONTRAST_OF_A_BACKGROUND));
    let shapes = SHAPES_WITH_WHAT_IS_AROUND.map(|pair| (pair, LEAST_CONTRAST_OF_A_SHAPE));
    let pairs = backgrounds.into_iter().chain(shapes);
    pairs
        .filter_map(|(tokens, least)| {
            let ratio = ratio_between(tokens, (written, appearance))?;
            (ratio < least).then(|| TokenFault::HardToTellApart {
                tokens: tokens.map(str::to_owned),
                appearance,
                ratio,
            })
        })
        .collect()
}

fn pointer_above_the_shown(written: &WrittenTokens, appearance: Appearance) -> Option<TokenFault> {
    let of_the_pointer = ratio_between([HOVER, PANEL], (written, appearance))?;
    let of_the_shown = ratio_between([SHOWN, PANEL], (written, appearance))?;
    (of_the_pointer >= of_the_shown).then(|| TokenFault::NotStronger {
        tokens: [SHOWN, HOVER].map(str::to_owned),
        appearance,
        ratios: [of_the_shown, of_the_pointer],
    })
}

#[must_use]
pub fn faults_of(written: &WrittenTokens) -> Vec<TokenFault> {
    let appearances = APPEARANCES.into_iter();
    appearances
        .flat_map(|appearance| {
            let mut faults = faint_ones(written, appearance);
            faults.extend(pointer_above_the_shown(written, appearance));
            faults
        })
        .collect()
}
