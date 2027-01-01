use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::told::Appearance;

use crate::appearances::APPEARANCES;
use crate::tokens::fault::TokenFault;
use crate::tokens::written::WrittenTokens;

const PANEL: &str = "color-background-panel";
const RAISED: &str = "color-background-raised";
const HOVER: &str = "color-background-hover";
const SHOWN: &str = "color-background-shown";

const LEAST_CONTRAST_OF_A_BACKGROUND: f64 = 1.15;
const BACKGROUNDS_WITH_WHAT_IS_AROUND: [[&str; 2]; 5] = [
    [HOVER, PANEL],
    [HOVER, RAISED],
    [SHOWN, PANEL],
    [SHOWN, RAISED],
    [SHOWN, HOVER],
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
    let pairs = BACKGROUNDS_WITH_WHAT_IS_AROUND.into_iter();
    pairs
        .filter_map(|tokens| {
            let ratio = ratio_between(tokens, (written, appearance))?;
            (ratio < LEAST_CONTRAST_OF_A_BACKGROUND).then(|| TokenFault::HardToTellApart {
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
