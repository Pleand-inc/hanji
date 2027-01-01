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
const ACCENT: &str = "color-background-accent";
const ACCENT_HOVER: &str = "color-background-accent-hover";
const ACCENT_PRESSED: &str = "color-background-accent-pressed";
const LINE_OF_THE_CHOSEN: &str = "color-border-accent";
const PAIRS: [[&str; 2]; 8] = [
    [HOVER, PANEL],
    [HOVER, RAISED],
    [SHOWN, PANEL],
    [SHOWN, RAISED],
    [SHOWN, HOVER],
    [ACCENT_HOVER, ACCENT],
    [ACCENT_PRESSED, ACCENT],
    [ACCENT_PRESSED, ACCENT_HOVER],
];
const PAIRS_OF_THE_LINE: [[&str; 2]; 2] =
    [[LINE_OF_THE_CHOSEN, RAISED], [LINE_OF_THE_CHOSEN, PANEL]];
const LIGHT_HOVER: (&str, &str) = ("tokens.scm", ":color-background-hover \"#dedee4\"");
const LIGHT_SHOWN: (&str, &str) = ("tokens.scm", ":color-background-shown \"#cfcfd8\"");

fn faults(shipped: &Shipped) -> Vec<TokenFault> {
    faults_of(&WrittenTokens::of(shipped).unwrap())
}

fn assert_the_one_faint_pair(
    faults: &[TokenFault],
    (pair, of): ([&str; 2], Appearance),
    wanted: f64,
) {
    let [
        TokenFault::HardToTellApart {
            tokens,
            appearance,
            ratio,
        },
    ] = faults
    else {
        panic!("{faults:#?}");
    };
    assert_eq!((tokens, *appearance), (&pair.map(str::to_owned), of));
    assert!((ratio - wanted).abs() < 0.0005, "{ratio}");
}

fn assert_each_reaches(pairs: &[[&str; 2]], least: f64) {
    let written = WrittenTokens::of(&shipped()).unwrap();

    for appearance in APPEARANCES {
        for pair in pairs {
            let [one, other] = pair.map(|name| written.color(name, appearance).unwrap());
            let ratio = contrast_of(one, other);
            assert!(ratio >= least, "{pair:?} in {appearance:?}: {ratio}");
        }
    }
    assert_eq!(faults(&shipped()), []);
}

#[test]
fn each_of_the_16_committed_pairs_can_be_told_apart() {
    assert_each_reaches(&PAIRS, 1.15);
}

#[test]
fn the_line_around_the_chosen_folder_can_be_seen_on_what_it_divides() {
    assert_each_reaches(&PAIRS_OF_THE_LINE, 3.0);
}

#[test]
fn a_line_around_the_chosen_folder_that_is_hardly_seen_is_named_with_its_ratio() {
    for ((before, after), pair, ratio) in [
        (
            ("#5b8def", "#3369cf"),
            ([LINE_OF_THE_CHOSEN, RAISED], Appearance::Dark),
            2.7653,
        ),
        (
            ("#2f6bdb", "#468def"),
            ([LINE_OF_THE_CHOSEN, PANEL], Appearance::Light),
            2.9999,
        ),
    ] {
        let line = |written: &str| format!(":{LINE_OF_THE_CHOSEN} \"{written}\"");

        let faults = faults(&shipped_with(("tokens.scm", &line(before)), &line(after)));

        assert_the_one_faint_pair(&faults, pair, ratio);
    }
}

#[test]
fn a_background_under_the_pointer_that_is_hardly_seen_is_named_with_its_ratio() {
    for (written, ratio) in [("#e8e8ec", 1.103), ("#e4e4e6", 1.146)] {
        let hover = format!(":color-background-hover \"{written}\"");

        let faults = faults(&shipped_with(LIGHT_HOVER, &hover));

        assert_the_one_faint_pair(&faults, ([HOVER, PANEL], Appearance::Light), ratio);
    }
}

#[test]
fn an_accent_that_does_not_change_in_the_light_appearance_alone_is_named() {
    for ([token, other], own, taken) in [
        ([ACCENT_HOVER, ACCENT], "#2258c4", "#2f6bdb"),
        ([ACCENT_PRESSED, ACCENT], "#1a47a1", "#2f6bdb"),
        ([ACCENT_PRESSED, ACCENT_HOVER], "#1a47a1", "#2258c4"),
    ] {
        let before = format!(":{token} \"{own}\"");
        let after = format!(":{token} \"{taken}\"");

        let faults = faults(&shipped_with(("tokens.scm", &before), &after));

        assert_the_one_faint_pair(&faults, ([token, other], Appearance::Light), 1.0);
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
