use hanji_lisp::{Group, Offer, Parameter, Shape, Takes};

use crate::offers::{
    MOST_BYTES_OF_A_TEXT_IN_A_TREE, Texts, any_integer, needing, number, offer, one_of, text,
};
use crate::sheet::MOST_POINTS_OF_A_NODE;

const MOST_POINTS_INSIDE_A_NODE: f64 = 1_000.0;

fn parameters(properties: Vec<(&str, Takes)>) -> Vec<Parameter> {
    properties
        .into_iter()
        .map(|(name, takes)| Parameter::new(name, takes))
        .collect()
}

fn of_each_node() -> Vec<Parameter> {
    parameters(vec![
        (":width", Takes::Anything),
        (":height", Takes::Anything),
        (":grow", number(0.0, 100.0)),
        (":background", Takes::Anything),
        (":border", Takes::Anything),
        (":border-top", Takes::Anything),
        (":border-bottom", Takes::Anything),
        (":border-left", Takes::Anything),
        (":border-right", Takes::Anything),
    ])
}

fn of_the_children() -> Vec<Parameter> {
    let of_the_row = parameters(vec![
        (":gap", number(0.0, MOST_POINTS_INSIDE_A_NODE)),
        (":align", one_of(&[":start", ":center", ":end", ":stretch"])),
        (":focus-border", Takes::Anything),
    ]);
    [padding(), of_the_row].concat()
}

fn padding() -> Vec<Parameter> {
    parameters(vec![(":padding", number(0.0, MOST_POINTS_INSIDE_A_NODE))])
}

fn radius() -> Vec<Parameter> {
    parameters(vec![(":radius", number(0.0, MOST_POINTS_INSIDE_A_NODE))])
}

fn of_the_pointer() -> Vec<Parameter> {
    parameters(vec![
        (":on-click", Takes::Anything),
        (":on-double-click", Takes::Anything),
        (":on-secondary-click", Takes::Anything),
        (":moves-tab", Takes::Anything),
        (":hover-background", Takes::Anything),
        (":pressed-background", Takes::Anything),
    ])
}

fn label() -> Vec<Parameter> {
    parameters(vec![(":label", text(MOST_BYTES_OF_A_TEXT_IN_A_TREE))])
}

fn of_a_drawing() -> Vec<Parameter> {
    parameters(vec![
        (":color", Takes::Anything),
        (":size", number(6.0, 72.0)),
    ])
}

fn of_a_text() -> Vec<Parameter> {
    parameters(vec![
        (":weight", one_of(&[":regular", ":bold"])),
        (":font", one_of(&[":interface", ":terminal"])),
        (":text-align", one_of(&[":start", ":center", ":end"])),
        (":name-of", any_integer()),
        (":find-field", Takes::Anything),
    ])
}

fn around_children(properties: Vec<Parameter>) -> Shape {
    Shape {
        properties,
        rest: Some(Parameter::new("child", Takes::Anything)),
        ..Shape::default()
    }
}

fn with_properties(properties: Vec<Parameter>) -> Shape {
    Shape {
        properties,
        ..Shape::default()
    }
}

fn around_others() -> Vec<Offer> {
    let of_a_box = [
        of_each_node(),
        of_the_children(),
        radius(),
        of_the_pointer(),
        label(),
    ]
    .concat();
    let of_a_scroll = [of_each_node(), of_the_children()].concat();
    vec![
        offer(
            ("row", Group::Building),
            around_children(of_a_box.clone()),
            &Texts {
                gives: "a node",
                sentence: "Lays its children beside each other.",
                example: "(row :gap 8 (text :weight :bold \"claude\") (text \"~/work\"))",
            },
        ),
        offer(
            ("column", Group::Building),
            around_children(of_a_box),
            &Texts {
                gives: "a node",
                sentence: "Lays its children below each other.",
                example: "(column :padding 4 (text \"claude\") (text \"codex\"))",
            },
        ),
        offer(
            ("scroll", Group::Building),
            around_children(of_a_scroll),
            &Texts {
                gives: "a node",
                sentence: "Is a column that scrolls when its children are higher than it.",
                example: "(scroll :grow 1 (text \"claude\") (text \"codex\"))",
            },
        ),
    ]
}

fn drawn() -> Vec<Offer> {
    vec![
        offer(
            ("text", Group::Building),
            Shape {
                needed: vec![Parameter::new(
                    "string",
                    text(MOST_BYTES_OF_A_TEXT_IN_A_TREE),
                )],
                ..with_properties(
                    [
                        of_each_node(),
                        of_the_pointer(),
                        label(),
                        of_a_drawing(),
                        of_a_text(),
                    ]
                    .concat(),
                )
            },
            &Texts {
                gives: "a node",
                sentence: "Draws one line of text, as high as one line of its `:size`.",
                example: "(text :size 12 :color \"#808080\" \"claude\")",
            },
        ),
        offer(
            ("turning-sign", Group::Building),
            with_properties([of_each_node(), label(), of_a_drawing()].concat()),
            &Texts {
                gives: "a node",
                sentence: "Draws a sign that turns.",
                example: "(turning-sign :size 12 :color \"#808080\")",
            },
        ),
        offer(
            ("percent", Group::Building),
            needing(vec![Parameter::new("number", number(0.0, 100.0))]),
            &Texts {
                gives: "a value for `:width` or `:height`",
                sentence: "Is a part of the width or the height of the node around.",
                example: "(row :width (percent 30))",
            },
        ),
        offer(
            ("at-most", Group::Building),
            needing(vec![Parameter::new(
                "points",
                number(0.0, f64::from(MOST_POINTS_OF_A_NODE)),
            )]),
            &Texts {
                gives: "a value for `:width` or `:height`",
                sentence: "Is the whole width or height of the node around, and so many points at \
                           most.",
                example: "(column :width (at-most 440))",
            },
        ),
    ]
}

fn places() -> Vec<Offer> {
    vec![
        offer(
            ("tab-bar", Group::Building),
            with_properties(of_each_node()),
            &Texts {
                gives: "a node",
                sentence: "Is the place of the part `:tab-bar`, in the part `:window` only.",
                example: "(tab-bar :height 30)",
            },
        ),
        offer(
            ("agent-list", Group::Building),
            with_properties(of_each_node()),
            &Texts {
                gives: "a node",
                sentence: "Is the place of the part `:agent-list`, in the part `:window` only.",
                example: "(agent-list :width 200)",
            },
        ),
        offer(
            ("agent-terminal", Group::Building),
            with_properties(of_each_node()),
            &Texts {
                gives: "a node",
                sentence: "Is the place of the agent terminal of the shown tab, in the part \
                           `:window` only.",
                example: "(agent-terminal :grow 1)",
            },
        ),
        offer(
            ("drawer", Group::Building),
            with_properties(of_each_node()),
            &Texts {
                gives: "a node",
                sentence: "Is the place of the drawer of the shown tab, in the part `:window` \
                           only, after `(agent-terminal)` in the same `column`. A closed drawer \
                           takes no space.",
                example: "(drawer :height (percent 40))",
            },
        ),
        offer(
            ("terminal-sample", Group::Building),
            with_properties([of_each_node(), padding(), radius()].concat()),
            &Texts {
                gives: "a node",
                sentence: "Is the place of a sample of a terminal, which the app draws with the \
                           options in force, in the part `:settings` and in an example only.",
                example: "(terminal-sample :height 104 :padding 16)",
            },
        ),
    ]
}

pub fn offers() -> Vec<Offer> {
    let value = offer(
        ("value", Group::BuildingAndRunning),
        needing(vec![Parameter::new("name", Takes::Symbol)]),
        &Texts {
            gives: "the value of the configuration with that name",
            sentence: "Reads a value that `define-value` declared.",
            example: "(value 'list-shown)",
        },
    );
    let key = offer(
        ("key-of", Group::BuildingAndRunning),
        needing(vec![Parameter::new("command", Takes::Symbol)]),
        &Texts {
            gives: "a string, which is empty when no key runs the command",
            sentence: "Gives the key that the menu bar shows for a command.",
            example: "(key-of 'new-tab)",
        },
    );
    let mut offers = [around_others(), drawn(), places()].concat();
    offers.extend([value, key]);
    offers
}
