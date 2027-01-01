#![cfg(test)]

use hanji_catalog::appearances::APPEARANCES;
use hanji_catalog::tokens::fault::TokenFault;
use hanji_catalog::tokens::steps::faults_of;
use hanji_catalog::tokens::written::WrittenTokens;
use hanji_configuration::contrast::contrast_of;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;

use crate::world::{changed, shipped, shipped_with};

const PANEL: &str = "color-background-panel";
const RAISED: &str = "color-background-raised";
const HOVER: &str = "color-background-hover";
const SHOWN: &str = "color-background-shown";
const PAIRS: [[&str; 2]; 5] = [
    [HOVER, PANEL],
    [HOVER, RAISED],
    [SHOWN, PANEL],
    [SHOWN, RAISED],
    [SHOWN, HOVER],
];
const LIGHT_HOVER: (&str, &str) = ("tokens.scm", ":color-background-hover \"#dedee4\"");
const LIGHT_SHOWN: (&str, &str) = ("tokens.scm", ":color-background-shown \"#cfcfd8\"");

fn faults(shipped: &Shipped) -> Vec<TokenFault> {
    faults_of(&WrittenTokens::of(shipped).unwrap())
}

fn assert_the_one_faint_pair(faults: &[TokenFault], wanted: f64) {
    let [
        TokenFault::HardToTellApart {
            tokens,
            appearance: Appearance::Light,
            ratio,
        },
    ] = faults
    else {
        panic!("{faults:#?}");
    };
    assert_eq!(tokens, &[HOVER, PANEL]);
    assert!((ratio - wanted).abs() < 0.0005, "{ratio}");
}

#[test]
fn each_of_the_10_committed_pairs_can_be_told_apart() {
    let written = WrittenTokens::of(&shipped()).unwrap();

    for appearance in APPEARANCES {
        for pair in PAIRS {
            let [one, other] = pair.map(|name| written.color(name, appearance).unwrap());
            let ratio = contrast_of(one, other);
            assert!(ratio >= 1.15, "{pair:?} in {appearance:?}: {ratio}");
        }
    }
    assert_eq!(faults(&shipped()), []);
}

#[test]
fn a_background_under_the_pointer_that_is_hardly_seen_is_named_with_its_ratio() {
    for (written, ratio) in [("#e8e8ec", 1.103), ("#e4e4e6", 1.146)] {
        let hover = format!(":color-background-hover \"{written}\"");

        let faults = faults(&shipped_with(LIGHT_HOVER, &hover));

        assert_the_one_faint_pair(&faults, ratio);
    }
}

#[test]
fn each_pair_of_one_color_in_the_dark_appearance_alone_is_named() {
    for ([token, other], own, taken) in [
        ([HOVER, PANEL], "#34343a", "#232326"),
        ([HOVER, RAISED], "#34343a", "#2a2a2e"),
        ([SHOWN, PANEL], "#3f3f46", "#232326"),
        ([SHOWN, RAISED], "#3f3f46", "#2a2a2e"),
        ([SHOWN, HOVER], "#3f3f46", "#34343a"),
    ] {
        let before = format!(":{token} \"{own}\"");
        let after = format!(":{token} \"{taken}\"");

        let faults = faults(&shipped_with(("tokens.scm", &before), &after));

        let of_one_color = TokenFault::HardToTellApart {
            tokens: [token, other].map(str::to_owned),
            appearance: Appearance::Dark,
            ratio: 1.0,
        };
        assert!(faults.contains(&of_one_color), "{faults:#?}");
        assert!(
            faults
                .iter()
                .all(|fault| fault.to_string().contains("in the dark appearance")),
            "{faults:#?}"
        );
    }
}

#[test]
fn a_pointer_that_is_stronger_than_the_shown_row_is_named_with_both() {
    let with_the_hover = shipped_with(LIGHT_HOVER, ":color-background-hover \"#cfcfd8\"");
    let shipped = changed(
        with_the_hover,
        LIGHT_SHOWN,
        ":color-background-shown \"#dedee4\"",
    );

    let faults = faults(&shipped);

    let [
        TokenFault::NotStronger {
            tokens,
            appearance: Appearance::Light,
            ratios: [of_the_shown, of_the_pointer],
        },
    ] = faults.as_slice()
    else {
        panic!("{faults:#?}");
    };
    assert_eq!(tokens, &[SHOWN, HOVER]);
    assert!(of_the_shown < of_the_pointer, "{faults:#?}");
}

#[test]
fn a_pointer_as_strong_as_the_shown_row_is_named() {
    let shipped = shipped_with(LIGHT_HOVER, ":color-background-hover \"#cfcfd8\"");

    let faults = faults(&shipped);

    assert!(
        faults
            .iter()
            .any(|fault| matches!(fault, TokenFault::NotStronger { .. })),
        "{faults:#?}"
    );
}
