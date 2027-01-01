#![cfg(test)]

use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::{Layout, Plan, Scrolls};
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::elements::ElementKind;
use hanji_configuration::pipe::picture::{TextAlign, TextLook};
use hanji_configuration::pipe::shape::{Area, Color, Point, Size};
use hanji_configuration::tree::{PlaceName, Trees};

use crate::world::{
    LINES, World, area_at, part_with, tab, three_tabs, tree_of, view_of, window_with,
    with_an_open_drawer,
};

const PLAIN: Color = Color {
    red: 1,
    green: 1,
    blue: 1,
    alpha: 255,
};
const RED: Color = Color {
    red: 255,
    green: 0,
    blue: 0,
    alpha: 255,
};

struct Laid {
    plan: Plan,
    layout: Layout,
}

impl Laid {
    fn out(node: &str, (width, height): (f32, f32)) -> Self {
        let plan = Plan {
            trees: Trees {
                window: tree_of(node),
                ..Trees::default()
            },
            size: Size { width, height },
            is_the_drawer_open: false,
            lines: LINES,
        };
        let layout = plan.layout(&Scrolls::default());
        Self { plan, layout }
    }

    fn at(&self, way: &[usize]) -> Area {
        area_at(&self.plan, &self.layout, (PartName::Window, way))
    }

    fn shapes(&self) -> Vec<Shape> {
        self.plan.shapes(&self.layout, (None, PLAIN))
    }
}

fn area((x, y): (f32, f32), (width, height): (f32, f32)) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

fn labels(shapes: &[Shape]) -> Vec<String> {
    shapes
        .iter()
        .flat_map(|shape| match shape {
            Shape::Text { text, .. } => vec![text.clone()],
            Shape::Group { shapes, .. } => labels(shapes),
            Shape::Fill { .. }
            | Shape::Outline { .. }
            | Shape::Field(_)
            | Shape::TurningSign { .. }
            | Shape::TerminalSample(_) => Vec::new(),
        })
        .collect()
}

fn with_the_drawer_open() -> World {
    World::seeing("", view_of(vec![with_an_open_drawer(tab(1, "하나"))]))
}

#[test]
fn the_places_of_the_window_lie_where_the_part_puts_them() {
    let world = with_the_drawer_open();
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let place = |name: PlaceName| plan.place_of(&layout, name).unwrap();

    assert_eq!(place(PlaceName::TabBar), area((0.0, 0.0), (1_200.0, 30.0)));
    assert_eq!(
        place(PlaceName::AgentList),
        area((0.0, 30.0), (200.0, 770.0))
    );
    assert_eq!(
        place(PlaceName::AgentTerminal),
        area((200.0, 30.0), (1_000.0, 462.0))
    );
    assert_eq!(
        place(PlaceName::Drawer),
        area((200.0, 492.0), (1_000.0, 308.0))
    );
}

#[test]
fn a_closed_drawer_takes_no_space() {
    let world = World::with("");
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());

    assert_eq!(
        plan.place_of(&layout, PlaceName::AgentTerminal),
        Some(area((200.0, 30.0), (1_000.0, 770.0)))
    );
    assert_eq!(plan.place_of(&layout, PlaceName::Drawer), None);
}

#[test]
fn a_row_divides_its_width_by_sizes_and_shares() {
    let row = "(row (row :width 200) (row :width (percent 30)) (row :grow 1) (row :grow 3))";
    let laid = Laid::out(row, (1_000.0, 20.0));

    let areas = [0, 1, 2, 3].map(|child| laid.at(&[child]));

    let across = [(0.0, 200.0), (200.0, 300.0), (500.0, 125.0), (625.0, 375.0)];
    assert_eq!(
        areas,
        across.map(|(x, width)| area((x, 0.0), (width, 20.0)))
    );
}

#[test]
fn a_child_with_a_share_gets_no_more_for_what_it_holds() {
    let row = "(row (row :grow 1 (row :width 200)) (row :grow 1))";
    let laid = Laid::out(row, (1_000.0, 20.0));

    assert_eq!(laid.at(&[0]), area((0.0, 0.0), (500.0, 20.0)));
    assert_eq!(laid.at(&[1]), area((500.0, 0.0), (500.0, 20.0)));
}

#[test]
fn a_percentage_is_of_the_space_inside_the_padding() {
    let row = "(row :padding 100 (row :width (percent 50)))";
    let laid = Laid::out(row, (1_000.0, 300.0));

    assert_eq!(laid.at(&[0]), area((100.0, 100.0), (400.0, 100.0)));
}

#[test]
fn a_greatest_width_is_the_whole_place_up_to_its_points() {
    let column = "(column :padding 10 :align :center (row :width (at-most 440) :height 20))";
    for (width, (x, width_of_the_row)) in [(960.0, (260.0, 440.0)), (300.0, (10.0, 280.0))] {
        let laid = Laid::out(column, (width, 100.0));

        assert_eq!(
            laid.at(&[0]),
            area((x, 10.0), (width_of_the_row, 20.0)),
            "{width}"
        );
    }
}

#[test]
fn a_greatest_height_is_the_whole_place_up_to_its_points() {
    let row =
        "(row (column :width 10 :height (at-most 40)) (column :width 10 :height (at-most 400)))";
    let laid = Laid::out(row, (100.0, 100.0));

    assert_eq!(laid.at(&[0]), area((0.0, 0.0), (10.0, 40.0)));
    assert_eq!(laid.at(&[1]), area((10.0, 0.0), (10.0, 100.0)));
}

#[test]
fn a_greatest_width_in_a_node_that_is_as_large_as_its_children_is_its_points() {
    let row = "(row (row (column :width (at-most 50))))";
    let laid = Laid::out(row, (1_000.0, 20.0));

    for way in [&[0][..], &[0, 0]] {
        assert_eq!(laid.at(way), area((0.0, 0.0), (50.0, 20.0)), "{way:?}");
    }
}

#[test]
fn a_line_takes_no_room() {
    for line in [":border", ":border-left"] {
        let row = format!("(row {line} \"#ff0000\" (row :grow 1))");
        let laid = Laid::out(&row, (100.0, 20.0));

        assert_eq!(laid.at(&[0]), area((0.0, 0.0), (100.0, 20.0)), "{line}");
    }
}

#[test]
fn a_scroll_shows_later_texts_after_the_wheel() {
    let scroll =
        "(scroll (map (lambda (index) (text :height 20 (number->string index))) (iota 10)))";
    let Laid { plan, layout } = Laid::out(scroll, (200.0, 100.0));
    assert_eq!(
        labels(&plan.shapes(&layout, (None, PLAIN))),
        ["0", "1", "2", "3", "4"]
    );

    let mut scrolls = Scrolls::default();
    let is_taken = scrolls.turn(&layout, (Point { x: 10.0, y: 10.0 }, 60.0));

    assert!(is_taken);
    let turned = plan.layout(&scrolls);
    assert_eq!(
        labels(&plan.shapes(&turned, (None, PLAIN))),
        ["3", "4", "5", "6", "7"]
    );
}

#[test]
fn a_row_is_drawn_with_its_background_its_edges_and_its_corners() {
    let column = "(column
      (row :height 20 :background \"#010101\" :border \"#ff0000\")
      (row :height 20 :background \"#010101\" :border-top \"#ff0000\" :border-bottom \"#00ff00\"
           :border-left \"#0000ff\" :border-right \"#ffff00\")
      (row :height 20 :background \"#010101\" :radius 6))";
    let fill = |area: Area, radius: f32, color: Color| Shape::Fill {
        area,
        radius,
        color,
    };
    let color = |red: u8, green: u8, blue: u8| Color {
        red,
        green,
        blue,
        alpha: 255,
    };
    let first = area((0.0, 0.0), (100.0, 20.0));
    let second = area((0.0, 20.0), (100.0, 20.0));

    assert_eq!(
        Laid::out(column, (100.0, 60.0)).shapes(),
        vec![
            fill(first, 0.0, PLAIN),
            Shape::Outline {
                area: first,
                radius: 0.0,
                color: RED,
                thickness: 1.0,
            },
            fill(second, 0.0, PLAIN),
            fill(area((0.0, 20.0), (100.0, 1.0)), 0.0, RED),
            fill(area((0.0, 39.0), (100.0, 1.0)), 0.0, color(0, 255, 0)),
            fill(area((0.0, 20.0), (1.0, 20.0)), 0.0, color(0, 0, 255)),
            fill(area((99.0, 20.0), (1.0, 20.0)), 0.0, color(255, 255, 0)),
            fill(area((0.0, 40.0), (100.0, 20.0)), 6.0, PLAIN),
        ]
    );
}

#[test]
fn each_other_node_is_drawn_with_its_background_and_its_edges() {
    let look = ":height 20 :background \"#010101\" :border \"#ff0000\"";
    let window = window_with(&format!(
        "(column :radius 6 :background \"#010101\" :border \"#ff0000\"
           (scroll {look}) (text {look} \"a\") (turning-sign {look}) (tab-bar {look})
           (agent-list {look}) (agent-terminal {look}) (drawer {look}))"
    ));
    let world = World::seeing(&window, view_of(vec![with_an_open_drawer(tab(1, "하나"))]));
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());

    let shapes = plan.shapes(&layout, (None, PLAIN)).into_iter();
    let drawn: Vec<Shape> = shapes
        .filter(|shape| matches!(shape, Shape::Fill { .. } | Shape::Outline { .. }))
        .collect();

    let whole = (area((0.0, 0.0), (1_200.0, 800.0)), 6.0);
    let children = (0..7).map(|place| {
        let area = area_at(&plan, &layout, (PartName::Window, &[place]));
        (area, 0.0)
    });
    let wanted: Vec<Shape> = [whole]
        .into_iter()
        .chain(children)
        .flat_map(|(area, radius)| {
            let fill = Shape::Fill {
                area,
                radius,
                color: PLAIN,
            };
            let outline = Shape::Outline {
                area,
                radius,
                color: RED,
                thickness: 1.0,
            };
            [fill, outline]
        })
        .collect();
    assert_eq!(drawn, wanted);
}

#[test]
fn there_is_room_around_and_between_the_children() {
    let row = "(row :padding 10 :gap 8 (row :width 50) (row :width 50))";
    let laid = Laid::out(row, (400.0, 60.0));

    assert_eq!(laid.at(&[0]), area((10.0, 10.0), (50.0, 40.0)));
    assert_eq!(laid.at(&[1]), area((68.0, 10.0), (50.0, 40.0)));
}

#[test]
fn a_child_without_a_width_fills_what_the_padding_of_a_column_and_of_a_scroll_leaves() {
    for kind in ["column", "scroll"] {
        let node = format!("({kind} :padding 10 (row :height 20))");
        let laid = Laid::out(&node, (100.0, 100.0));

        assert_eq!(laid.at(&[0]), area((10.0, 10.0), (80.0, 20.0)), "{kind}");
    }
}

#[test]
fn children_are_aligned_across_the_direction() {
    for (align, y, height) in [
        (":start", 0.0, 20.0),
        (":center", 10.0, 20.0),
        (":end", 20.0, 20.0),
        (":stretch", 0.0, 40.0),
    ] {
        let row = format!("(row :align {align} (column :width 50 (row :height 20)))");

        let laid = Laid::out(&row, (100.0, 40.0));

        assert_eq!(laid.at(&[0]), area((0.0, y), (50.0, height)), "{align}");
    }
}

#[test]
fn a_column_and_a_scroll_put_a_gap_between_their_children_and_align_them() {
    for kind in ["column", "scroll"] {
        let node = format!(
            "({kind} :gap 8 :align :end (row :width 50 :height 20) (row :width 50 :height 20))"
        );
        let laid = Laid::out(&node, (100.0, 100.0));

        assert_eq!(laid.at(&[0]), area((50.0, 0.0), (50.0, 20.0)), "{kind}");
        assert_eq!(laid.at(&[1]), area((50.0, 28.0), (50.0, 20.0)), "{kind}");
    }
}

#[test]
fn a_percentage_of_a_node_that_is_as_large_as_its_children_is_no_size() {
    let row = "(row (row (row :width (percent 50) (row :width 100))))";
    let across = Laid::out(row, (1_000.0, 20.0));
    let column = "(column (row (row :height (percent 50) (row :width 100 :height 20))))";
    let down = Laid::out(column, (100.0, 800.0));

    for way in [&[0][..], &[0, 0]] {
        for laid in [&across, &down] {
            assert_eq!(laid.at(way), area((0.0, 0.0), (100.0, 20.0)), "{way:?}");
        }
    }
}

#[test]
fn a_percentage_below_a_node_that_is_as_large_as_its_children_is_no_size() {
    let child = "(row :width (percent 50) (row :width 100 :height 20))";
    for between in ["row (row", "row (row :grow 1", "column (column"] {
        let row = format!("(row ({between} {child})))");
        let laid = Laid::out(&row, (1_000.0, 20.0));

        let whole = area((0.0, 0.0), (100.0, 20.0));
        assert_eq!(laid.at(&[0, 0, 0]), whole, "{between}");
    }
}

#[test]
fn a_percentage_in_a_part_whose_place_has_no_size_is_no_size() {
    let world = World::with(&format!(
        "{} {}",
        window_with("(row (agent-list) (agent-terminal :grow 1))"),
        part_with("(row (row :width (percent 50) (row :width 100)))")
    ));
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());

    let child = area_at(&plan, &layout, (PartName::AgentList, &[0]));

    assert_eq!(child, area((0.0, 0.0), (100.0, 800.0)));
}

#[test]
fn a_percentage_is_of_a_node_that_takes_what_is_left() {
    let half = "(row :width (percent 50) :height 20)";
    for (row, way, x) in [
        (format!("(row (row :grow 1 {half}))"), &[0, 0], 0.0),
        (format!("(row (row (text \"a\") {half}))"), &[0, 1], 500.0),
        (format!("(column (row {half}))"), &[0, 0], 0.0),
    ] {
        let laid = Laid::out(&row, (1_000.0, 20.0));

        assert_eq!(laid.at(way), area((x, 0.0), (500.0, 20.0)), "{row}");
    }
}

fn looks_in(row: &str) -> Vec<(TextLook, Color)> {
    Laid::out(row, (300.0, 40.0))
        .shapes()
        .into_iter()
        .filter_map(|shape| {
            if let Shape::Text { look, color, .. } = shape {
                Some((look, color))
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_text_is_drawn_with_its_look() {
    let row = "(row :gap 8
      (text :width 50 :size 20 :color \"#ff0000\" :font :terminal \"a\")
      (text :width 50 :weight :regular :font :interface \"a\")
      (text :width 50 :weight :bold \"claude\"))";

    let looks: Vec<(bool, bool, Color)> = looks_in(row)
        .into_iter()
        .map(|(look, color)| (look.is_in_the_font_of_the_terminal, look.is_bold, color))
        .collect();

    assert_eq!(
        looks,
        [
            (true, false, RED),
            (false, false, PLAIN),
            (false, true, PLAIN),
        ]
    );
    let at_20_points = TextLook {
        is_in_the_font_of_the_terminal: true,
        is_bold: false,
        size: 20.0,
    };
    assert_eq!(looks_in(row)[0], (at_20_points, RED));
}

#[test]
fn a_text_fills_its_width_wherever_its_words_stand_in_it() {
    let column = "(column
      (text :text-align :center \"닫기\")
      (text :text-align :end \"닫기\")
      (text :text-align :start \"닫기\")
      (text \"닫기\"))";

    let laid = Laid::out(column, (100.0, 120.0));

    let drawn: Vec<(f32, f32, TextAlign)> = laid
        .shapes()
        .into_iter()
        .map(|shape| {
            let Shape::Text { area, align, .. } = shape else {
                panic!("{shape:?} is no text");
            };
            (area.x, area.width, align)
        })
        .collect();
    assert_eq!(
        drawn,
        [
            (0.0, 100.0, TextAlign::Center),
            (0.0, 100.0, TextAlign::End),
            (0.0, 100.0, TextAlign::Start),
            (0.0, 100.0, TextAlign::Start),
        ]
    );
}

#[test]
fn a_turning_sign_is_drawn_red_at_12_points() {
    let row = "(row :align :start (turning-sign :size 12 :color \"#ff0000\"))";

    assert_eq!(
        Laid::out(row, (100.0, 40.0)).shapes(),
        vec![Shape::TurningSign {
            area: area((0.0, 0.0), (12.0, 12.0)),
            color: RED,
        }]
    );
}

#[test]
fn a_node_that_is_used_is_read_hovered_and_edited() {
    let world = World::with(&part_with(
        "(column (row :height 20 :label \"검색\" :hover-background \"#222222\"
                      :on-click '(new-tab)
           (text :name-of 3 \"review\")))",
    ));
    let plan = world.plan();
    let layout = plan.layout(&Scrolls::default());
    let row = area_at(&plan, &layout, (PartName::AgentList, &[0]));

    let read = plan.read_aloud(&layout, (1, None));
    assert!(read.iter().any(|held| {
        held.element.label == "검색"
            && matches!(held.element.kind, ElementKind::EntryOfAList { .. })
            && held
                .order
                .as_ref()
                .is_some_and(|order| order.command == "new-tab")
    }));
    let is_dark = |pointer: Option<Point>| {
        plan.shapes(&layout, (pointer, PLAIN)).iter().any(|shape| {
            matches!(shape, Shape::Fill { area, color, .. } if *area == row && color.red == 0x22)
        })
    };
    assert!(is_dark(Some(Point { x: 10.0, y: 35.0 })));
    assert!(!is_dark(None));
    let text = plan.text_with_the_name_of(&layout, three_tabs().tabs[2].tab.number);
    assert_eq!(
        text.unwrap().area,
        area_at(&plan, &layout, (PartName::AgentList, &[0, 0]))
    );
}

fn list_with_the_status(status: &str) -> Vec<Area> {
    let column = format!(
        "(column (row (text \"결제\") (text :width 60 \"{status}\")) (row (text \"둘째\")))"
    );
    let laid = Laid::out(&column, (300.0, 200.0));
    vec![laid.at(&[0, 0]), laid.at(&[0, 1]), laid.at(&[1, 0])]
}

#[test]
fn a_status_that_gets_a_word_moves_nothing() {
    assert_eq!(list_with_the_status(""), list_with_the_status("허락 필요"));
}

#[test]
fn a_text_is_as_high_as_one_line_of_its_size() {
    let laid = Laid::out(
        "(column (text :size 12 \"\") (text :size 24 \"\"))",
        (100.0, 100.0),
    );

    let (first, second) = (12.0 * LINES.of_macos, 24.0 * LINES.of_macos);
    assert_eq!(laid.at(&[0]), area((0.0, 0.0), (100.0, first)));
    assert_eq!(laid.at(&[1]), area((0.0, first), (100.0, second)));
}

#[test]
fn a_text_in_a_column_is_as_wide_as_the_column_inside_its_padding() {
    for string in [String::new(), "a".repeat(40)] {
        let column = format!("(column :padding 10 (text :size 12 \"{string}\"))");
        let laid = Laid::out(&column, (100.0, 100.0));

        let line = 12.0 * LINES.of_macos;
        assert_eq!(laid.at(&[0]), area((10.0, 10.0), (80.0, line)));
    }
}

#[test]
fn a_row_that_stretches_leaves_a_text_and_a_turning_sign_their_height() {
    let row = "(row :align :stretch (text :size 12 \"a\") (turning-sign :size 12))";
    let laid = Laid::out(row, (100.0, 40.0));

    let heights = [0, 1].map(|child| laid.at(&[child]).height);
    assert_eq!(heights, [12.0 * LINES.of_macos, 12.0]);
}

#[test]
fn a_column_without_a_width_is_as_wide_as_its_child_and_a_text_takes_the_rest() {
    let row = "(row (column (row :width 100 :height 10)) (text :size 12 \"\"))";
    let laid = Laid::out(row, (300.0, 15.0));

    assert_eq!(laid.at(&[0]), area((0.0, 0.0), (100.0, 15.0)));
    assert_eq!(laid.at(&[1]), area((100.0, 0.0), (200.0, 15.0)));
}

#[test]
fn a_child_that_is_too_wide_is_drawn_to_the_edge_of_its_row_alone() {
    let row = "(row (row :width 200 :background \"#ff0000\")
                    (row :width 200 :background \"#010101\"))";
    let fill = |area: Area, color: Color| Shape::Fill {
        area,
        radius: 0.0,
        color,
    };

    assert_eq!(
        Laid::out(row, (300.0, 20.0)).shapes(),
        vec![
            fill(area((0.0, 0.0), (200.0, 20.0)), RED),
            Shape::Group {
                area: area((200.0, 0.0), (100.0, 20.0)),
                shapes: vec![fill(area((200.0, 0.0), (200.0, 20.0)), PLAIN)],
            },
        ]
    );
}

#[test]
fn two_texts_without_a_width_share_what_is_left() {
    for string in [String::new(), "a".repeat(40)] {
        let row =
            format!("(row (row :width 100) (text :size 12 \"{string}\") (text :size 12 \"\"))");
        let laid = Laid::out(&row, (300.0, 15.0));

        assert_eq!(laid.at(&[1]), area((100.0, 0.0), (100.0, 15.0)));
        assert_eq!(laid.at(&[2]), area((200.0, 0.0), (100.0, 15.0)));
    }
}
