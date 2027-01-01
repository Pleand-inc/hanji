#![cfg(test)]

use hanji_configuration::lines::application::{LinesJudgedAlone, LinesTogether};
use hanji_configuration::lines::left_out::LeftOut;
use hanji_configuration::lines::meaning::{
    Act, Names, TakenByAColor, TakenByAToken, TakenByAnOption, ValueOfAToken,
};
use hanji_configuration::options::Options;
use hanji_lisp::{Argument, Data, Kind, Span};

pub const FILE: &str = "hanjirc";
pub const LOOK: &str = "looks/paper";

const COLORS_OF_THE_WINDOW: [&str; 21] = [
    "color-text-primary",
    "color-text-quiet",
    "color-text-waiting",
    "color-text-error",
    "color-text-done",
    "color-text-on-accent",
    "color-background-panel",
    "color-background-raised",
    "color-background-shown",
    "color-background-hover",
    "color-background-accent",
    "color-background-accent-hover",
    "color-background-accent-pressed",
    "color-background-page",
    "color-background-track",
    "color-background-thumb",
    "color-background-off",
    "color-background-off-hover",
    "color-background-knob",
    "color-border-edge",
    "color-border-accent",
];
const SIZES_OF_TEXT: [&str; 5] = [
    "text-title",
    "text-sign",
    "text-body",
    "text-name",
    "text-small",
];
const SIZES: [&str; 20] = [
    "size-list",
    "size-start",
    "size-page",
    "size-row",
    "size-folder",
    "size-setting",
    "size-sample",
    "size-line",
    "size-main-button",
    "size-mark",
    "size-control",
    "size-button",
    "size-choice",
    "size-wide-choice",
    "size-number",
    "size-switch",
    "size-knob",
    "size-command-palette",
    "size-command-field",
    "size-command",
];
const GAPS_AND_CORNERS: [&str; 19] = [
    "spacing-page",
    "spacing-folder",
    "spacing-list",
    "spacing-rows",
    "spacing-groups",
    "spacing-title",
    "spacing-setting",
    "spacing-sample",
    "spacing-row",
    "spacing-in-row",
    "spacing-lines",
    "spacing-control",
    "spacing-track",
    "spacing-bar",
    "radius-control",
    "radius-choice",
    "radius-switch",
    "radius-knob",
    "radius-group",
];

fn one_of(words: &[&str]) -> TakenByAnOption {
    TakenByAnOption::OneOf(words.iter().map(|word| (*word).to_owned()).collect())
}

fn number(least: f64, most: f64) -> TakenByAToken {
    TakenByAToken::Number { least, most }
}

pub fn names() -> Names {
    let options = [
        ("new-tab-folder", TakenByAnOption::Folder),
        ("new-tab-command", TakenByAnOption::Command),
        ("new-tab-resume-command", TakenByAnOption::CommandOrOff),
        ("start-agents", one_of(&["when-shown", "at-once"])),
        ("start-maximised", TakenByAnOption::Switch),
        ("notifications", TakenByAnOption::Switch),
        ("font-families", TakenByAnOption::Texts),
        (
            "font-size",
            TakenByAnOption::Number {
                least: 6.0,
                most: 72.0,
            },
        ),
        (
            "window-padding-x",
            TakenByAnOption::Number {
                least: 0.0,
                most: 100.0,
            },
        ),
        ("bright-bold", TakenByAnOption::Switch),
        (
            "opacity",
            TakenByAnOption::Number {
                least: 0.2,
                most: 1.0,
            },
        ),
        ("cursor-shape", one_of(&["block", "bar", "underline"])),
        ("cursor-blink", TakenByAnOption::Switch),
        ("copy-on-select", TakenByAnOption::Switch),
        ("option-key", one_of(&["alt", "characters"])),
        (
            "quick-terminal-position",
            one_of(&["top", "bottom", "left", "right"]),
        ),
        (
            "quick-terminal-size",
            TakenByAnOption::Percentage {
                least: 10.0,
                most: 100.0,
            },
        ),
        ("quick-terminal-autohide", TakenByAnOption::Switch),
        ("relay", TakenByAnOption::RelayOrOff),
    ];
    let drawer = TakenByAToken::Percentage {
        least: 0.0,
        most: 100.0,
    };
    let tokens = COLORS_OF_THE_WINDOW
        .map(|name| (name, TakenByAToken::Color))
        .into_iter()
        .chain(SIZES_OF_TEXT.map(|name| (name, number(6.0, 72.0))))
        .chain(SIZES.map(|name| (name, number(0.0, 10_000.0))))
        .chain([("size-drawer", drawer)])
        .chain(GAPS_AND_CORNERS.map(|name| (name, number(0.0, 1_000.0))));
    let of_their_own = [
        ("foreground", TakenByAColor::Color),
        ("bold", TakenByAColor::ColorOrOff),
        ("background", TakenByAColor::Color),
        ("cursor", TakenByAColor::Color),
        ("cursor-text", TakenByAColor::ColorOrOff),
        ("selection", TakenByAColor::Color),
        ("selection-text", TakenByAColor::ColorOrOff),
    ]
    .map(|(name, takes)| (name.to_owned(), takes));
    let colors = of_their_own
        .into_iter()
        .chain((0..16).map(|place| (format!("color-{place}"), TakenByAColor::Color)));
    Names {
        options: options
            .into_iter()
            .map(|(name, takes)| (name.to_owned(), takes))
            .collect(),
        tokens: tokens
            .map(|(name, takes)| (name.to_owned(), takes))
            .collect(),
        colors: colors
            .map(|(name, takes)| (format!("terminal-{name}"), takes))
            .collect(),
    }
}

pub fn alone(file: &str, text: &str) -> LinesJudgedAlone {
    LinesJudgedAlone::of((file, text), &names())
}

pub fn lines(text: &str) -> LinesTogether {
    alone(FILE, text).together(|_| Ok(()))
}

pub fn lines_with_a_look(text: &str, look: &str) -> LinesTogether {
    lines(text).over(alone(LOOK, look), |_| Ok(()))
}

pub fn applied(lines: &LinesTogether) -> Vec<Act> {
    lines.applied().map(|line| line.act.clone()).collect()
}

pub fn faults(lines: &LinesTogether) -> Vec<(String, Kind)> {
    lines
        .left_out()
        .map(|left_out| {
            let failure = &left_out.failure;
            (failure.place.to_string(), failure.kind)
        })
        .collect()
}

pub fn acts(text: &str) -> Vec<Act> {
    let lines = lines(text);
    assert_eq!(faults(&lines), [], "{text}");
    applied(&lines)
}

pub fn act(text: &str) -> Act {
    let mut acts = acts(text);
    assert_eq!(acts.len(), 1, "{text}");
    acts.remove(0)
}

pub fn fault(text: &str) -> LeftOut {
    let lines = lines(text);
    assert_eq!(applied(&lines), [], "{text}");
    let mut left_out: Vec<LeftOut> = lines.left_out().cloned().collect();
    assert_eq!(left_out.len(), 1, "{text}");
    left_out.remove(0)
}

pub fn assert_the_fault(text: &str, kind: Kind, at: &str) {
    let failure = fault(text).failure;
    assert_eq!(failure.kind, kind, "{text}: {failure}");
    let line = text.lines().next().unwrap();
    let from = usize::try_from(failure.place.column).unwrap() - 1;
    let to = usize::try_from(failure.place.end_column).unwrap() - 1;
    let marked: String = line.chars().skip(from).take(to - from).collect();
    assert_eq!(marked, at, "{text}: {failure}");
}

pub fn text(text: &str) -> Data {
    Data::Text(text.to_owned())
}

pub fn texts(words: &[&str]) -> Data {
    Data::List(words.iter().map(|word| text(word)).collect())
}

pub fn option(name: &str, value: Data) -> Act {
    Act::SetsAnOption {
        name: name.to_owned(),
        value,
    }
}

pub fn token(name: &str, value: ValueOfAToken) -> Act {
    Act::SetsAToken {
        name: name.to_owned(),
        value,
    }
}

pub fn colors(light: &str, dark: &str) -> ValueOfAToken {
    ValueOfAToken::Colors {
        light: light.to_owned(),
        dark: dark.to_owned(),
    }
}

pub fn points(points: i64) -> ValueOfAToken {
    ValueOfAToken::Number(Data::Integer(points))
}

pub fn options_of(text: &str) -> Options {
    let mut options = Options::default();
    for act in acts(text) {
        let Act::SetsAnOption { name, value } = act else {
            panic!("{act:?} sets no option");
        };
        let argument = Argument {
            data: value,
            span: Span::default(),
            items: Vec::new(),
        };
        options.take(&format!(":{name}"), &argument).unwrap();
    }
    options
}
