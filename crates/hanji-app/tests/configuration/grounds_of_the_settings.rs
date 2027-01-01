#![cfg(test)]

use hanji_configuration::lines::writing::lines_of_the_default;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::tree::{Length, Node, NodeKind, PlaceName, Style, Tree};
use hanji_lisp::Kind;

use crate::drawing::shipped_by_hanji;
use crate::lines_on_the_window::{
    applied, color, in_each_appearance, nodes_of, place, with_the_settings,
};
use crate::world::{World, at, language};

const GROUPS: usize = 4;
const HEIGHT_OF_A_TRACK: f32 = 28.0;
const SHOWN: [&str; 2] = ["#cfcfd8", "#3f3f46"];

type Grounds = [Option<Color>; 4];

fn styles_of_the_cards(nodes: &[Node]) -> Vec<Style> {
    let mut regions = nodes.iter().filter(|node| node.kind == NodeKind::Scroll);
    let column = regions.next().unwrap().children[0];
    let groups = nodes[column].children.iter().skip(1);
    groups
        .map(|group| {
            let card = nodes[*group].children.last().unwrap();
            nodes[*card].style.clone()
        })
        .collect()
}

fn tracks_in(nodes: &[Node]) -> Vec<&Node> {
    let tracks = nodes.iter().filter(|node| {
        node.style.height == Some(Length::Points(HEIGHT_OF_A_TRACK))
            && node.style.background.is_some()
    });
    tracks.collect()
}

fn the_one_color(colors: impl IntoIterator<Item = Option<Color>>) -> Option<Color> {
    let colors: Vec<Option<Color>> = colors.into_iter().collect();
    assert!(
        colors.windows(2).all(|pair| pair[0] == pair[1]),
        "{colors:?}"
    );
    colors.first().copied().flatten()
}

fn grounds_in(world: &World) -> Grounds {
    let nodes = nodes_of(world, PartName::Settings);
    let cards = styles_of_the_cards(&nodes);
    assert_eq!(cards.len(), GROUPS);
    let tracks = tracks_in(&nodes);
    let on_the_tracks = tracks.iter().flat_map(|track| track.children.iter());
    let chosen = on_the_tracks.filter_map(|choice| nodes[*choice].style.background);
    [
        nodes[Tree::ROOT].style.background,
        the_one_color(cards.into_iter().map(|style| style.background)),
        the_one_color(tracks.iter().map(|track| track.style.background)),
        the_one_color(chosen.map(Some)),
    ]
}

fn grounds_of(world: World) -> [Grounds; 2] {
    in_each_appearance(with_the_settings(world), grounds_in)
}

fn grounds(written: [&str; 4]) -> Grounds {
    written.map(|written| Some(color(written)))
}

#[test]
fn a_panel_that_a_line_sets_alone_is_that_of_the_page_the_cards_and_the_tracks() {
    for files in [
        vec![(
            "hanjirc",
            "set color-background-panel #1e1e2e\nset color-text-primary #cdd6f4",
        )],
        vec![
            ("hanjirc", "look paper"),
            ("looks/paper", "set color-background-panel #1e1e2e"),
        ],
        vec![
            ("hanjirc", "look paper\nset color-background-panel #1e1e2e"),
            ("looks/paper", "set color-background-panel #fbf7ee"),
        ],
    ] {
        let panel = "#1e1e2e";
        assert_eq!(
            grounds_of(applied(&files)),
            SHOWN.map(|shown| grounds([panel, panel, panel, shown])),
            "{files:?}"
        );
    }
}

#[test]
fn a_chosen_choice_takes_the_colour_of_the_shown_tab_beside_a_panel() {
    let lines = "set color-background-panel #1e1e2e\nset color-background-shown #45475a";
    let with_two_more =
        format!("{lines}\nset color-background-thumb #585b70\nset color-background-track #313244");

    let of_the_shown = grounds_of(applied(&[("hanjirc", lines)]));
    let of_their_own = grounds_of(applied(&[("hanjirc", &with_two_more)]));

    let panel = "#1e1e2e";
    assert_eq!(of_the_shown, [grounds([panel, panel, panel, "#45475a"]); 2]);
    assert_eq!(
        of_their_own,
        [grounds([panel, panel, "#313244", "#585b70"]); 2]
    );
}

#[test]
fn a_shown_tab_that_a_line_sets_alone_is_that_of_no_choice() {
    let world = applied(&[("hanjirc", "set color-background-shown #45475a")]);

    assert_eq!(
        grounds_of(world),
        [
            grounds(["#ffffff", "#f6f6f8", "#e6e6ea", "#ffffff"]),
            grounds(["#18181a", "#222226", "#2e2e34", "#4b4b54"]),
        ]
    );
}

#[test]
fn the_settings_have_the_two_colours_of_the_panel_of_a_look() {
    let world = applied(&[
        ("hanjirc", "look paper"),
        ("looks/paper", "set color-background-panel #fbf7ee #2a2620"),
    ]);

    let [light, dark] = ["#fbf7ee", "#2a2620"];
    assert_eq!(
        grounds_of(world),
        [
            grounds([light, light, light, SHOWN[0]]),
            grounds([dark, dark, dark, SHOWN[1]]),
        ]
    );
}

#[test]
fn a_line_for_the_raised_surface_holds_beside_one_for_the_panel_in_each_order() {
    let raised = "set color-background-raised #ffffff #333333";
    let panel = "set color-background-panel #eeeeee #222222";
    for lines in [[raised, panel], [panel, raised]] {
        let world = applied(&[("hanjirc", &lines.join("\n"))]);

        assert_eq!(
            grounds_of(world),
            [
                grounds(["#eeeeee", "#ffffff", "#eeeeee", SHOWN[0]]),
                grounds(["#222222", "#333333", "#222222", SHOWN[1]]),
            ],
            "{lines:?}"
        );
    }
}

#[test]
fn a_line_for_the_page_holds_beside_one_for_the_panel_in_each_order() {
    let page = "set color-background-page #ffffff #111111";
    let panel = "set color-background-panel #eeeeee #222222";
    for lines in [[page, panel], [panel, page]] {
        let world = applied(&[("hanjirc", &lines.join("\n"))]);

        assert_eq!(
            grounds_of(world),
            [
                grounds(["#ffffff", "#eeeeee", "#eeeeee", SHOWN[0]]),
                grounds(["#111111", "#222222", "#222222", SHOWN[1]]),
            ],
            "{lines:?}"
        );
    }
}

#[test]
fn a_line_for_one_ground_holds_beside_one_for_the_panel_in_the_other_file() {
    let panel = "set color-background-panel #eeeeee";
    for (ground, [page, card]) in [
        ("raised", ["#eeeeee", "#ffffff"]),
        ("page", ["#ffffff", "#eeeeee"]),
    ] {
        let line = format!("set color-background-{ground} #ffffff");
        for (of_the_look, of_the_file) in [(line.as_str(), panel), (panel, line.as_str())] {
            let world = applied(&[
                ("hanjirc", &format!("look paper\n{of_the_file}")),
                ("looks/paper", of_the_look),
            ]);

            assert_eq!(
                grounds_of(world),
                SHOWN.map(|shown| grounds([page, card, "#eeeeee", shown])),
                "{of_the_look}"
            );
        }
    }
}

#[test]
fn a_card_keeps_its_line_on_a_panel_that_has_its_colour() {
    let lines = "set color-background-panel #1e1e2e\nset color-border-edge #45475a";
    let world = with_the_settings(applied(&[("hanjirc", lines)]));

    let cards = in_each_appearance(world, |world| {
        styles_of_the_cards(&nodes_of(world, PartName::Settings))
    });

    for styles in cards {
        assert_eq!(styles.len(), GROUPS);
        for style in styles {
            assert_eq!(style.background, Some(color("#1e1e2e")));
            assert_eq!(style.borders.around, Some(color("#45475a")));
        }
    }
}

#[test]
fn a_line_that_was_left_out_gives_the_settings_no_colour() {
    let panel = "#1e1e2e";
    for (lines, places, wanted) in [
        (
            "set color-background-panel red",
            vec!["hanjirc:1:28"],
            [
                ["#ffffff", "#f6f6f8", "#e6e6ea", "#ffffff"],
                ["#18181a", "#222226", "#2e2e34", "#4b4b54"],
            ],
        ),
        (
            "set color-background-panel #1e1e2e\nset color-background-raised red\n\
             set color-background-page red",
            vec!["hanjirc:2:29", "hanjirc:3:27"],
            SHOWN.map(|shown| [panel, panel, panel, shown]),
        ),
    ] {
        let world = World::of_hanji(&[("hanjirc", lines)]);

        let left_out: Vec<_> = places.iter().map(|place| at(place, Kind::Value)).collect();
        assert_eq!(world.left_out(), left_out, "{lines}");
        assert_eq!(grounds_of(world), wanted.map(grounds), "{lines}");
    }
}

#[test]
fn the_settings_keep_the_colours_of_the_printed_lines_under_another_panel() {
    let printed = lines_of_the_default((&language(), &shipped_by_hanji())).unwrap();
    let printed = printed.join("\n");
    let changes = [
        (
            "set color-background-panel #f3f3f5 #232326",
            "set color-background-panel #1e1e2e",
        ),
        (
            "set color-text-primary #1d1d1f #e6e6e8",
            "set color-text-primary #cdd6f4",
        ),
    ];
    let lines = changes.iter().fold(printed, |lines, (before, after)| {
        assert_eq!(lines.matches(before).count(), 1, "{before}: {lines}");
        lines.replace(before, after)
    });
    let files = [("hanjirc", lines.as_str())];

    let backgrounds = in_each_appearance(applied(&files), |world| {
        place(world, PlaceName::AgentList).style.background
    });

    assert_eq!(backgrounds, [Some(color("#1e1e2e")); 2]);
    assert_eq!(
        grounds_of(applied(&files)),
        [
            [Some(color("#ffffff")), Some(color("#f6f6f8")), None, None],
            [Some(color("#18181a")), Some(color("#222226")), None, None],
        ]
    );
}
