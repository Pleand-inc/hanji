#![cfg(test)]

use hanji_configuration::color::color_written;
use hanji_configuration::keys::Combination;
use hanji_configuration::layout::{NodePlace, Plan, Scrolls};
use hanji_configuration::lines::meaning::{Names, TakenByAToken};
use hanji_configuration::lines::writing::lines_of_the_default;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::runtime::Notifications;
use hanji_configuration::terminal::colors::Rgb;
use hanji_configuration::tree::{
    Length, Node, NodeKind, PlaceName, Style, TextOfANode, Tree, Trees,
};
use hanji_lisp::Kind;
use hanji_protocol::numbers::TabNumber;

use crate::drawing::{draw_with, shipped_by_hanji};
use crate::read_document::ReadDocument;
use crate::tools::printed;
use crate::world::{
    Home, World, at, language, part_with, tab, three_tabs, view_of, with_an_open_drawer,
};

const ROW_OF_THE_EXAMPLES: &str = "목록의 줄/상태 없음";
const HEIGHT_OF_THE_TERMINALS: f32 = 800.0;
#[cfg(windows)]
const CHOICES_OF_THE_SETTINGS: usize = 18;
#[cfg(not(windows))]
const CHOICES_OF_THE_SETTINGS: usize = 20;

fn applied(files: &[(&str, &str)]) -> World {
    let world = World::of_hanji(files);
    assert_eq!(world.left_out(), [], "{files:?}");
    world
}

fn color(written: &str) -> Color {
    color_written(written).unwrap()
}

fn nodes_of(world: &World, part: PartName) -> Vec<Node> {
    world.runtime.trees().of(part).unwrap().nodes().to_vec()
}

fn nodes_of_each_part(world: &World) -> Vec<Vec<Node>> {
    [PartName::Window, PartName::AgentList]
        .map(|part| nodes_of(world, part))
        .into()
}

fn row_of(world: &World, number: u64) -> Node {
    let mut nodes = nodes_of(world, PartName::AgentList).into_iter();
    nodes
        .find(|node| node.moves_tab == Some(TabNumber(number)))
        .unwrap()
}

fn texts_of_the_first_row(world: &World) -> [TextOfANode; 2] {
    let nodes = nodes_of(world, PartName::AgentList);
    let name = nodes
        .iter()
        .position(|node| node.name_of() == Some(TabNumber(1)))
        .unwrap();
    [name, name + 1].map(|number| nodes[number].text().unwrap().clone())
}

fn place(world: &World, name: PlaceName) -> Node {
    let mut nodes = nodes_of(world, PartName::Window).into_iter();
    nodes.find(|node| node.place() == Some(name)).unwrap()
}

fn in_each_appearance<Seen>(mut world: World, see: impl Fn(&World) -> Seen) -> [Seen; 2] {
    [Appearance::Light, Appearance::Dark].map(|appearance| {
        world.change_the_view(|view| view.appearance = appearance);
        see(&world)
    })
}

fn with_the_settings(mut world: World) -> World {
    world
        .runtime
        .set_the_settings(Some(Notifications::AreAllowed));
    world.settle();
    world
}

fn styles_of_the_groups(world: World) -> [Vec<Style>; 2] {
    in_each_appearance(with_the_settings(world), |world| {
        let nodes = nodes_of(world, PartName::Settings);
        let mut regions = nodes.iter().filter(|node| node.kind == NodeKind::Scroll);
        let groups = regions.next().unwrap().children.iter();
        groups.map(|group| nodes[*group].style.clone()).collect()
    })
}

fn backgrounds_of_the_groups(world: World) -> [Vec<Option<Color>>; 2] {
    styles_of_the_groups(world).map(|styles| styles.iter().map(|style| style.background).collect())
}

fn four_of(written: &str) -> Vec<Option<Color>> {
    vec![Some(color(written)); 4]
}

fn heights_of_the_rows(world: &World) -> [Option<Length>; 3] {
    [1, 2, 3].map(|number| row_of(world, number).style.height)
}

fn rows_of(points: f32) -> [Option<Length>; 3] {
    [Some(Length::Points(points)); 3]
}

fn with_the_color(mut node: Node, [from, to]: [Color; 2]) -> Node {
    for held in [
        &mut node.style.background,
        &mut node.style.hover_background,
        &mut node.style.pressed_background,
    ] {
        if *held == Some(from) {
            *held = Some(to);
        }
    }
    node
}

fn height_of_the_drawn_row(name: &str, lines: &str) -> f32 {
    let home = Home::named(name);
    home.write("hanjirc", lines);
    let output = draw_with(&shipped_by_hanji(), (&home, &[ROW_OF_THE_EXAMPLES]));
    assert_eq!(output.status, 0, "{}", output.errors);
    let document = ReadDocument::of(&printed(&output));
    let rows = document.elements.iter();
    let heights: Vec<f32> = rows.map(|row| row.area.height).collect();
    assert!(heights.contains(&document.size.height), "{heights:?}");
    document.size.height
}

#[test]
fn a_colour_of_a_line_is_drawn_in_its_appearance_and_no_other_node_changes() {
    let default = in_each_appearance(World::of_hanji(&[]), nodes_of_each_part);

    let files = [("hanjirc", "set color-background-shown #d2e3ff #24344f")];
    let drawn = in_each_appearance(applied(&files), |world| {
        (row_of(world, 1).style.background, nodes_of_each_part(world))
    });

    let changes = [["#cfcfd8", "#d2e3ff"], ["#3f3f46", "#24344f"]];
    for ((nodes, change), (background, drawn)) in default.into_iter().zip(changes).zip(drawn) {
        let change = change.map(color);
        assert_eq!(background, Some(change[1]));
        let wanted = nodes.into_iter().map(|nodes| {
            let nodes = nodes.into_iter();
            nodes
                .map(|node| with_the_color(node, change))
                .collect::<Vec<_>>()
        });
        assert_eq!(drawn, wanted.collect::<Vec<_>>());
    }
}

#[test]
fn one_colour_of_a_line_is_drawn_in_both_appearances() {
    let world = applied(&[("hanjirc", "set color-border-edge #7a7a7a")]);

    let borders = in_each_appearance(world, |world| {
        place(world, PlaceName::AgentList).style.borders.right
    });

    assert_eq!(borders, [Some(color("#7a7a7a")); 2]);
}

#[test]
fn a_row_under_the_pointer_lets_through_what_is_behind_it() {
    let world = applied(&[("hanjirc", "set color-background-hover #d2e3ff80")]);

    let hover = row_of(&world, 2).style.hover_background.unwrap();

    assert_eq!((hover, hover.alpha), (color("#d2e3ff80"), 0x80));
}

#[test]
fn a_size_of_a_line_is_that_of_each_row_and_of_its_name() {
    let world = applied(&[("hanjirc", "set size-row 54\nset text-name 15")]);

    assert_eq!(heights_of_the_rows(&world), rows_of(54.0));
    let [name, _] = texts_of_the_first_row(&world);
    assert!((name.size - 15.0).abs() < f32::EPSILON);
}

#[test]
fn a_size_at_an_end_of_its_range_is_drawn_without_a_fault() {
    let tokens = Names::of(&shipped_by_hanji()).tokens.into_iter();
    let ends = tokens.flat_map(|(name, takes)| {
        let values = match takes {
            TakenByAToken::Color => Vec::new(),
            TakenByAToken::Number { least, most } => vec![least.to_string(), most.to_string()],
            TakenByAToken::Percentage { least, most } => {
                vec![format!("{least}%"), format!("{most}%")]
            }
        };
        values
            .into_iter()
            .map(move |value| format!("set {name} {value}"))
    });
    let ends: Vec<String> = ends.collect();
    assert_eq!(ends.len(), 58);
    for line in ends {
        let world = applied(&[("hanjirc", &line)]);

        assert_eq!(world.notices(), Vec::<String>::new(), "{line}");
        assert_eq!(world.runtime.layers().lines.applied().count(), 1, "{line}");
    }
}

#[test]
fn the_four_words_come_into_force_beside_a_scheme_file() {
    let world = applied(&[
        ("init.scm", "(bind-key \"cmd+r\" 'close-tab)"),
        (
            "hanjirc",
            "set font-size 15\nbind cmd+k new-tab\nunbind cmd+o\nlook paper",
        ),
        ("looks/paper", "set size-row 54"),
    ]);

    let layers = world.runtime.layers();
    let command = |key: &str| {
        let order = layers.order_of(Combination::written(key).unwrap());
        order.map(|order| order.command.as_str())
    };
    assert_eq!(
        ["cmd+r", "cmd+k", "cmd+o"].map(command),
        [Some("close-tab"), Some("new-tab"), None]
    );
    assert_eq!(layers.options.font_size, Some(15.0));
    assert_eq!(heights_of_the_rows(&world), rows_of(54.0));
}

#[test]
fn a_gap_a_radius_and_a_colour_of_text_are_drawn() {
    let world = applied(&[(
        "hanjirc",
        "set spacing-rows 6\nset radius-control 0\nset color-text-quiet #777777",
    )]);

    let drawn = in_each_appearance(world, |world| {
        let list = nodes_of(world, PartName::AgentList);
        let mut lists = list.iter().filter(|node| node.kind == NodeKind::Scroll);
        let gap = lists.next().unwrap().style.gap;
        let [_, second] = texts_of_the_first_row(world);
        (gap, row_of(world, 1).style.radius, second.color)
    });

    assert_eq!(drawn, [(6.0, 0.0, Some(color("#777777"))); 2]);
}

#[test]
fn a_token_reaches_each_part_that_reads_it() {
    let world = applied(&[("hanjirc", "set color-background-panel #fbf7ee")]);

    let world = with_the_settings(world);

    let settings = nodes_of(&world, PartName::Settings);
    let panel = Some(color("#fbf7ee"));
    assert_eq!(settings[Tree::ROOT].style.background, panel);
    assert_eq!(place(&world, PlaceName::AgentList).style.background, panel);
}

#[test]
fn the_raised_surface_has_the_colour_of_a_panel_that_a_line_sets_alone() {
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
        assert_eq!(
            backgrounds_of_the_groups(applied(&files)),
            [four_of("#1e1e2e"), four_of("#1e1e2e")],
            "{files:?}"
        );
    }
}

#[test]
fn the_raised_surface_has_the_two_colours_of_the_panel_of_a_look() {
    let world = applied(&[
        ("hanjirc", "look paper"),
        ("looks/paper", "set color-background-panel #fbf7ee #2a2620"),
    ]);

    assert_eq!(
        backgrounds_of_the_groups(world),
        [four_of("#fbf7ee"), four_of("#2a2620")]
    );
}

#[test]
fn a_line_for_the_raised_surface_holds_beside_one_for_the_panel_in_each_order() {
    let raised = "set color-background-raised #ffffff #333333";
    let panel = "set color-background-panel #eeeeee #222222";
    for lines in [[raised, panel], [panel, raised]] {
        let world = applied(&[("hanjirc", &lines.join("\n"))]);

        assert_eq!(
            backgrounds_of_the_groups(world),
            [four_of("#ffffff"), four_of("#333333")],
            "{lines:?}"
        );
    }
}

#[test]
fn a_line_for_the_raised_surface_holds_beside_one_for_the_panel_in_the_other_file() {
    let raised = "set color-background-raised #ffffff";
    let panel = "set color-background-panel #eeeeee";
    for (of_the_look, of_the_file) in [(raised, panel), (panel, raised)] {
        let world = applied(&[
            ("hanjirc", &format!("look paper\n{of_the_file}")),
            ("looks/paper", of_the_look),
        ]);

        assert_eq!(
            backgrounds_of_the_groups(world),
            [four_of("#ffffff"), four_of("#ffffff")],
            "{of_the_look}"
        );
    }
}

#[test]
fn a_group_keeps_its_edge_on_a_panel_that_has_its_colour() {
    let lines = "set color-background-panel #1e1e2e\nset color-border-edge #45475a";

    let groups = styles_of_the_groups(applied(&[("hanjirc", lines)]));

    for styles in groups {
        assert_eq!(styles.len(), 4);
        for style in styles {
            assert_eq!(style.background, Some(color("#1e1e2e")));
            assert_eq!(style.borders.around, Some(color("#45475a")));
        }
    }
}

#[test]
fn a_line_that_was_left_out_gives_the_raised_surface_no_colour() {
    for (lines, place, wanted) in [
        (
            "set color-background-panel red",
            "hanjirc:1:28",
            ["#fbfbfc", "#2a2a2e"],
        ),
        (
            "set color-background-panel #1e1e2e\nset color-background-raised red",
            "hanjirc:2:29",
            ["#1e1e2e", "#1e1e2e"],
        ),
    ] {
        let world = World::of_hanji(&[("hanjirc", lines)]);

        assert_eq!(world.left_out(), [at(place, Kind::Value)], "{lines}");
        let groups = backgrounds_of_the_groups(world);
        assert_eq!(groups, wanted.map(four_of), "{lines}");
    }
}

#[test]
fn the_raised_surface_keeps_the_colour_of_the_printed_lines_under_another_panel() {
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

    let backgrounds = in_each_appearance(with_the_settings(applied(&files)), |world| {
        nodes_of(world, PartName::Settings)[Tree::ROOT]
            .style
            .background
    });

    assert_eq!(backgrounds, [Some(color("#1e1e2e")); 2]);
    assert_eq!(
        backgrounds_of_the_groups(applied(&files)),
        [four_of("#fbfbfc"), four_of("#2a2a2e")]
    );
}

#[test]
fn a_frame_that_a_line_leaves_no_height_gives_its_choices_none() {
    for lines in [
        "set spacing-track 14",
        "set size-control 4",
        "set spacing-track 14\nset size-control 4",
    ] {
        let world = with_the_settings(applied(&[("hanjirc", lines)]));

        assert_eq!(world.notices(), Vec::<String>::new(), "{lines}");
        let settings = world.runtime.trees().of(PartName::Settings).unwrap();
        let plan = Plan {
            trees: Trees {
                window: settings.clone(),
                ..Trees::default()
            },
            ..world.plan()
        };
        let placed = plan.layout(&Scrolls::default()).placed.into_iter();
        let choices = placed.filter(|placed| {
            let node = plan.node(placed.node).unwrap();
            let mut orders = node.on_click.iter();
            orders.any(|order| order.command == "save-setting")
        });
        let heights: Vec<f32> = choices.map(|choice| choice.area.height).collect();
        assert_eq!(heights, [0.0; CHOICES_OF_THE_SETTINGS], "{lines}");
    }
}

#[test]
fn an_open_drawer_takes_the_share_of_a_line() {
    let view = view_of(vec![with_an_open_drawer(tab(1, "하나"))]);
    let world = World::of_hanji_seeing(&[("hanjirc", "set size-drawer 50%")], view);
    assert_eq!(world.left_out(), []);

    let layout = world.plan().layout(&Scrolls::default());

    let nodes = nodes_of(&world, PartName::Window);
    let is_the_drawer = |node: &Node| node.place() == Some(PlaceName::Drawer);
    let drawer = NodePlace {
        part: PartName::Window,
        number: nodes.iter().position(is_the_drawer).unwrap(),
    };
    let mut placed = layout.placed.iter();
    let area = placed.find(|placed| placed.node == drawer).unwrap().area;
    assert!((area.height - HEIGHT_OF_THE_TERMINALS / 2.0).abs() < f32::EPSILON);
}

#[test]
fn the_document_of_an_example_has_the_size_of_a_line() {
    let without = height_of_the_drawn_row("lines-draw-without", "");
    let with = height_of_the_drawn_row("lines-draw-with", "set size-row 54");

    assert_eq!([without, with], [46.0, 54.0]);
}

#[test]
fn a_part_of_the_person_keeps_its_own_size() {
    let init = part_with(
        "(column (map (lambda (tab) (row :height 30 :moves-tab (get tab :id))) (get view :tabs)))",
    );

    let world = applied(&[("init.scm", &init), ("hanjirc", "set size-row 54")]);

    assert_eq!(heights_of_the_rows(&world), rows_of(30.0));
}

#[test]
fn a_look_is_drawn_in_each_appearance_on_the_window_and_in_the_terminals() {
    let world = applied(&[
        ("hanjirc", "look paper"),
        (
            "looks/paper",
            "set color-background-panel #fbf7ee #2a2620\nset terminal-background #fffdf7 #1f1c17",
        ),
    ]);

    let appearances = world.runtime.layers().options.description().appearances;
    let of_the_terminals = [appearances.light, appearances.dark].map(|colors| colors.background);
    assert_eq!(
        of_the_terminals,
        [Rgb::new(0xff, 0xfd, 0xf7), Rgb::new(0x1f, 0x1c, 0x17)]
    );
    let panels = in_each_appearance(world, |world| {
        place(world, PlaceName::AgentList).style.background
    });
    assert_eq!(panels, ["#fbf7ee", "#2a2620"].map(color).map(Some));
}

#[test]
fn a_line_of_the_file_is_drawn_over_that_of_the_look() {
    let world = applied(&[
        (
            "hanjirc",
            "set size-row 54\nlook paper\nset color-background-panel #ffffff\n\
             set terminal-background #000000",
        ),
        (
            "looks/paper",
            "set color-background-panel #fbf7ee\nset size-row 50\nset terminal-background #fffdf7",
        ),
    ]);

    assert_eq!(heights_of_the_rows(&world), rows_of(54.0));
    let panel = place(&world, PlaceName::AgentList).style.background;
    assert_eq!(panel, Some(color("#ffffff")));
    let appearances = world.runtime.layers().options.description().appearances;
    assert_eq!(appearances.light.background, Rgb::new(0, 0, 0));
}

#[test]
fn a_row_has_the_size_of_the_look_under_a_line_that_was_left_out() {
    let world = World::of_hanji(&[
        ("hanjirc", "look paper\nset size-row 50%"),
        ("looks/paper", "set size-row 54"),
    ]);

    assert_eq!(heights_of_the_rows(&world), rows_of(54.0));
    assert_eq!(world.left_out(), [at("hanjirc:2:14", Kind::Value)]);
}

#[test]
fn a_look_of_another_person_changes_colours_and_sizes_alone() {
    let review = "(define-command 'review (lambda () (log-message \"review\")))";
    let default = World::of_hanji(&[("init.scm", review)]);

    let world = World::of_hanji(&[
        ("init.scm", review),
        ("hanjirc", "look paper"),
        (
            "looks/paper",
            "set color-background-panel #fbf7ee\nbind cmd+t review\nunbind cmd+w\n\
             set new-tab-command curl example.org\nset new-tab-folder ~/other\n\
             set font-size 20\nlook night",
        ),
    ]);

    let panel = place(&world, PlaceName::AgentList).style.background;
    assert_eq!(panel, Some(color("#fbf7ee")));
    let places = [
        "looks/paper:2:1",
        "looks/paper:3:1",
        "looks/paper:4:5",
        "looks/paper:5:5",
        "looks/paper:6:5",
        "looks/paper:7:1",
    ];
    assert_eq!(
        world.left_out(),
        places.map(|place| at(place, Kind::NotAllowedHere))
    );
    let [layers, of_the_default] = [&world, &default].map(|world| world.runtime.layers());
    assert_eq!(layers.options, of_the_default.options);
    for binding in &of_the_default.default.definitions.bindings {
        assert_eq!(
            layers.order_of(binding.key),
            of_the_default.order_of(binding.key)
        );
    }
}

#[test]
fn a_size_is_drawn_again_when_its_line_is_saved_and_when_its_look_goes_away() {
    let mut world = World::of_hanji_seeing(&[], three_tabs());
    assert_eq!(heights_of_the_rows(&world), rows_of(46.0));

    world.save_the_files(&[
        ("hanjirc", "look paper"),
        ("looks/paper", "set size-row 54"),
    ]);
    assert_eq!(heights_of_the_rows(&world), rows_of(54.0));

    world.save_the_files(&[("hanjirc", "look paper")]);
    assert_eq!(heights_of_the_rows(&world), rows_of(46.0));
    assert_eq!(world.left_out(), [at("hanjirc:1:6", Kind::File)]);
}
