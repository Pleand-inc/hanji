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
const PAIRS: [[&str; 2]; 13] = [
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
const PAIRS_OF_THE_LINE: [[&str; 2]; 4] = [
    [LINE_OF_THE_CHOSEN, RAISED],
    [LINE_OF_THE_CHOSEN, PAGE],
    [LINE_OF_THE_CHOSEN, TRACK],
    [LINE_OF_THE_CHOSEN, THUMB],
];
const PAIRS_OF_THE_SWITCH: [[&str; 2]; 6] = [
    [ACCENT, RAISED],
    [OFF, RAISED],
    [KNOB, ACCENT],
    [KNOB, ACCENT_HOVER],
    [KNOB, OFF],
    [KNOB, OFF_HOVER],
];
const LIGHT_HOVER: (&str, &str) = ("tokens.scm", ":color-background-hover \"#dedee4\"");
const LIGHT_SHOWN: (&str, &str) = ("tokens.scm", ":color-background-shown \"#cfcfd8\"");

fn faults(shipped: &Shipped) -> Vec<TokenFault> {
    faults_of(&WrittenTokens::of(shipped).unwrap())
}

fn shipped_with_the_color(token: &str, [before, after]: [&str; 2]) -> Shipped {
    let line = |written: &str| format!(":{token} \"{written}\"");
    shipped_with(("tokens.scm", &line(before)), &line(after))
}

fn assert_the_faint_pair_is_named(
    faults: &[TokenFault],
    (pair, of): ([&str; 2], Appearance),
    wanted: f64,
) {
    let mut ratios = Vec::new();
    for fault in faults {
        let TokenFault::HardToTellApart {
            tokens,
            appearance,
            ratio,
        } = fault
        else {
            panic!("{fault}");
        };
        assert_eq!(*appearance, of, "{fault}");
        if *tokens == pair.map(str::to_owned) {
            ratios.push(*ratio);
        }
    }
    let [ratio] = ratios.as_slice() else {
        panic!("{pair:?} in {faults:#?}");
    };
    assert!((ratio - wanted).abs() < 0.00005, "{pair:?}: {ratio}");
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
fn each_of_the_26_committed_ratios_of_a_background_can_be_told_apart() {
    assert_each_reaches(&PAIRS, 1.15);
}

#[test]
fn the_line_in_the_accent_can_be_seen_on_what_it_divides() {
    assert_each_reaches(&PAIRS_OF_THE_LINE, 3.0);
}

#[test]
fn a_switch_and_its_knob_can_be_seen_on_what_is_around_them() {
    assert_each_reaches(&PAIRS_OF_THE_SWITCH, 3.0);
}

#[test]
fn a_line_in_the_accent_that_is_hardly_seen_is_named_with_its_ratio() {
    for (values, pair, ratio) in [
        (
            ["#6f9cf3", "#2b59b0"],
            ([LINE_OF_THE_CHOSEN, RAISED], Appearance::Dark),
            2.38417,
        ),
        (
            ["#6f9cf3", "#5b8def"],
            ([LINE_OF_THE_CHOSEN, THUMB], Appearance::Dark),
            2.6714,
        ),
        (
            ["#2f6bdb", "#5c95ef"],
            ([LINE_OF_THE_CHOSEN, PAGE], Appearance::Light),
            2.99981,
        ),
        (
            ["#2f6bdb", "#4f86e8"],
            ([LINE_OF_THE_CHOSEN, TRACK], Appearance::Light),
            2.85582,
        ),
    ] {
        let faults = faults(&shipped_with_the_color(LINE_OF_THE_CHOSEN, values));

        assert_the_faint_pair_is_named(&faults, pair, ratio);
    }
}

#[test]
fn a_switch_that_is_hardly_seen_is_named_with_its_ratio() {
    for (token, values, (appearance, ratio)) in [
        (OFF, ["#8a8a94", "#c9c9d1"], (Appearance::Light, 1.52493)),
        (OFF, ["#7c7c86", "#45454d"], (Appearance::Dark, 1.66926)),
        (OFF, ["#8a8a94", "#8f8f8f"], (Appearance::Light, 2.99626)),
        (ACCENT, ["#3369cf", "#2b59b0"], (Appearance::Dark, 2.38417)),
        (ACCENT, ["#2f6bdb", "#9fc0ff"], (Appearance::Light, 1.69805)),
    ] {
        let faults = faults(&shipped_with_the_color(token, values));

        assert_the_faint_pair_is_named(&faults, ([token, RAISED], appearance), ratio);
    }
}

#[test]
fn a_knob_in_the_color_of_what_is_around_it_is_named_in_each_appearance() {
    for (appearance, off_hover, taken) in [
        (
            Appearance::Light,
            "#74747e",
            [
                (ACCENT, "#2f6bdb"),
                (ACCENT_HOVER, "#2258c4"),
                (OFF, "#8a8a94"),
                (OFF_HOVER, "#74747e"),
            ],
        ),
        (
            Appearance::Dark,
            "#8c8c96",
            [
                (ACCENT, "#3369cf"),
                (ACCENT_HOVER, "#2b59b0"),
                (OFF, "#7c7c86"),
                (OFF_HOVER, "#8c8c96"),
            ],
        ),
    ] {
        for (other, value) in taken {
            let knob =
                |written: &str| format!(":{OFF_HOVER} \"{off_hover}\"\n   :{KNOB} \"{written}\"");

            let faults = faults(&shipped_with(
                ("tokens.scm", &knob("#ffffff")),
                &knob(value),
            ));

            assert_the_faint_pair_is_named(&faults, ([KNOB, other], appearance), 1.0);
        }
    }
}

#[test]
fn a_background_under_the_pointer_that_is_hardly_seen_is_named_with_its_ratio() {
    for (written, ratio) in [("#e8e8ec", 1.10269), ("#e4e4e6", 1.14577)] {
        let faults = faults(&shipped_with_the_color(HOVER, ["#dedee4", written]));

        assert_the_faint_pair_is_named(&faults, ([HOVER, PANEL], Appearance::Light), ratio);
    }
}

#[test]
fn an_accent_that_does_not_change_in_the_light_appearance_alone_is_named() {
    for ([token, other], values) in [
        ([ACCENT_HOVER, ACCENT], ["#2258c4", "#2f6bdb"]),
        ([ACCENT_PRESSED, ACCENT], ["#1a47a1", "#2f6bdb"]),
        ([ACCENT_PRESSED, ACCENT_HOVER], ["#1a47a1", "#2258c4"]),
    ] {
        let faults = faults(&shipped_with_the_color(token, values));

        assert_the_faint_pair_is_named(&faults, ([token, other], Appearance::Light), 1.0);
    }
}

#[test]
fn each_pair_of_one_color_in_the_dark_appearance_alone_is_named() {
    for ([token, other], values) in [
        ([HOVER, PANEL], ["#34343a", "#232326"]),
        ([HOVER, RAISED], ["#34343a", "#222226"]),
        ([HOVER, PAGE], ["#34343a", "#18181a"]),
        ([SHOWN, PANEL], ["#3f3f46", "#232326"]),
        ([SHOWN, RAISED], ["#3f3f46", "#222226"]),
        ([SHOWN, PAGE], ["#3f3f46", "#18181a"]),
        ([SHOWN, HOVER], ["#3f3f46", "#34343a"]),
        ([SHOWN, TRACK], ["#3f3f46", "#2e2e34"]),
        ([THUMB, TRACK], ["#4b4b54", "#2e2e34"]),
        ([OFF_HOVER, OFF], ["#8c8c96", "#7c7c86"]),
    ] {
        let faults = faults(&shipped_with_the_color(token, values));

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

    let stronger = faults.iter().find_map(|fault| {
        let TokenFault::NotStronger {
            tokens,
            appearance,
            ratios,
        } = fault
        else {
            return None;
        };
        Some((tokens.clone(), *appearance, *ratios))
    });
    let (tokens, appearance, [of_the_shown, of_the_pointer]) = stronger.unwrap();
    assert_eq!(tokens, [SHOWN, HOVER]);
    assert_eq!(appearance, Appearance::Light);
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
