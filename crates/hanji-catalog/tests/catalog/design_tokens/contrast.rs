#![cfg(test)]

use hanji_catalog::appearances::APPEARANCES;
use hanji_catalog::tokens::contrast::faults_of;
use hanji_catalog::tokens::fault::TokenFault;
use hanji_catalog::tokens::written::WrittenTokens;
use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;

use crate::world::{changed, committed, shipped, shipped_with};

const QUIET: (&str, &str) = ("tokens.scm", ":color-text-quiet \"#55555c\"");
const PANEL: (&str, &str) = ("tokens.scm", ":color-background-panel \"#f3f3f5\"");

fn ratios_too_low(shipped: &Shipped) -> Vec<(String, String, Appearance, f64)> {
    let written = WrittenTokens::of(shipped).unwrap();
    let faults = faults_of(&committed(), &written).into_iter();
    faults
        .map(|fault| {
            let TokenFault::HardToRead {
                token,
                background,
                appearance,
                ratio,
            } = fault
            else {
                panic!("{fault}");
            };
            (token, background, appearance, ratio)
        })
        .collect()
}

#[test]
fn each_of_the_48_committed_ratios_of_a_text_can_be_read() {
    let written = WrittenTokens::of(&shipped()).unwrap();
    let mut count = 0;

    for token in &committed().tokens {
        let name = token.name.value().unwrap();
        for background in token.stands_on.items() {
            for appearance in APPEARANCES {
                let [text, ground] =
                    [name, background].map(|name| written.color(name, appearance).unwrap());
                let ratio = contrast_of(text, ground);
                assert!(ratio >= 4.5, "{name} on {background}: {ratio}");
                count += 1;
            }
        }
    }

    assert_eq!(count, 48);
    assert_eq!(ratios_too_low(&shipped()), []);
}

#[test]
fn the_contrast_of_black_and_white_is_21_in_either_order() {
    let grey = |part: u8| Color {
        red: part,
        green: part,
        blue: part,
        alpha: u8::MAX,
    };

    for pair in [(grey(0), grey(255)), (grey(255), grey(0))] {
        let ratio = contrast_of(pair.0, pair.1);
        assert!((ratio - 21.0).abs() < 1e-9, "{ratio}");
    }
}

#[test]
fn a_ratio_that_is_too_low_names_the_pair_and_the_appearance() {
    let shipped = shipped_with(QUIET, ":color-text-quiet \"#8a8a90\"");

    let too_low = ratios_too_low(&shipped);

    let on_the_shown = too_low.iter().find(|(token, background, _, _)| {
        token == "color-text-quiet" && background == "color-background-shown"
    });
    let (_, _, appearance, ratio) = on_the_shown.unwrap();
    assert_eq!(*appearance, Appearance::Light);
    assert!((ratio - 2.218).abs() < 0.001, "{ratio}");
    assert!(
        too_low
            .iter()
            .all(|(token, _, appearance, _)| token == "color-text-quiet"
                && *appearance == Appearance::Light),
        "{too_low:#?}"
    );
}

#[test]
fn a_ratio_is_not_rounded() {
    let with_the_text = shipped_with(QUIET, ":color-text-quiet \"#787583\"");
    let shipped = changed(with_the_text, PANEL, ":color-background-panel \"#ffffff\"");

    let too_low = ratios_too_low(&shipped);

    let on_the_panel = too_low.iter().find(|(token, background, _, _)| {
        token == "color-text-quiet" && background == "color-background-panel"
    });
    let (_, _, _, ratio) = on_the_panel.unwrap();
    assert!((ratio - 4.496).abs() < 0.0005, "{ratio}");
}
