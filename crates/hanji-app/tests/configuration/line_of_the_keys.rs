#![cfg(test)]

use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::{Layout, Plan, Scrolls};
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::{Area, Color, Size};
use hanji_configuration::tree::Trees;

use crate::world::{LINES, tree_of};

const OF_THE_TERMINALS: Color = opaque((1, 1, 1));
const OF_THE_COLUMN: Color = opaque((255, 0, 0));
const OF_THE_ROW: Color = opaque((0, 255, 0));
const SIZE: Size = Size {
    width: 300.0,
    height: 100.0,
};

const fn opaque((red, green, blue): (u8, u8, u8)) -> Color {
    Color {
        red,
        green,
        blue,
        alpha: 255,
    }
}

fn laid_out(node: &str) -> (Plan, Layout) {
    let plan = Plan {
        trees: Trees {
            window: tree_of(node),
            ..Trees::default()
        },
        size: SIZE,
        is_the_drawer_open: false,
        lines: LINES,
    };
    let layout = plan.layout(&Scrolls::default());
    (plan, layout)
}

fn line_and_what_is_seen_after_scrolling(node: &str, number: usize) -> [Area; 2] {
    let (plan, before) = laid_out(node);
    let mut scrolls = Scrolls::default();
    let place_in = |layout: &Layout| plan.places_to_press(layout, PartName::Window)[number];
    assert!(plan.scroll_to_the_line((&before, &mut scrolls), &place_in(&before)));

    let after = plan.layout(&scrolls);
    assert!(!plan.scroll_to_the_line((&after, &mut scrolls), &place_in(&after)));
    let line = plan.line_around(&after, (place_in(&after), OF_THE_TERMINALS));
    if let Some(Shape::Group { area: seen, shapes }) = line
        && let [Shape::Outline { area, .. }] = shapes[..]
    {
        [area, seen]
    } else {
        panic!("{node}")
    }
}

fn lines_in(node: &str) -> Vec<Shape> {
    let (plan, layout) = laid_out(node);
    let places = plan.places_to_press(&layout, PartName::Window).into_iter();
    places
        .filter_map(|placed| plan.line_around(&layout, (placed, OF_THE_TERMINALS)))
        .collect()
}

fn colors_in(node: &str) -> Vec<Color> {
    let lines = lines_in(node).into_iter();
    lines
        .filter_map(|line| {
            if let Shape::Group { shapes, .. } = line
                && let [Shape::Outline { color, .. }] = shapes[..]
            {
                Some(color)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn a_line_of_two_points_stands_two_points_around_the_place() {
    let node = "(column :padding 10
      (row :width 80 :height 20 :radius 6 :on-click '(new-tab)))";
    assert_eq!(
        lines_in(node),
        [Shape::Group {
            area: Area::at_the_origin(SIZE),
            shapes: vec![Shape::Outline {
                area: Area {
                    x: 6.0,
                    y: 6.0,
                    width: 88.0,
                    height: 28.0,
                },
                radius: 10.0,
                color: OF_THE_TERMINALS,
                thickness: 2.0,
            }],
        }]
    );
}

#[test]
fn the_line_has_the_colour_of_the_nearest_node_that_names_one() {
    let node = "(column :focus-border \"#ff0000\"
      (row :height 20 :on-click '(new-tab))
      (row :height 20 :on-click '(new-tab) :focus-border \"#00ff00\")
      (row :height 20 :focus-border \"#00ff00\" (row :width 20 :on-click '(new-tab))))";
    assert_eq!(colors_in(node), [OF_THE_COLUMN, OF_THE_ROW, OF_THE_ROW]);
}

#[test]
fn a_line_in_a_scroll_is_cut_where_the_scroll_ends() {
    let node = "(column
      (row :height 30)
      (scroll :height 40 (row :height 90 :on-click '(new-tab))))";
    let [Shape::Group { area, .. }] = lines_in(node)[..] else {
        panic!("{:?}", lines_in(node));
    };
    assert_eq!([area.y, area.height], [30.0, 40.0]);
}

#[test]
fn a_row_a_column_and_a_scroll_give_the_line_of_a_place_in_them_its_colour() {
    for kind in ["row", "column", "scroll"] {
        let node = format!(
            "(column ({kind} :height 40 :focus-border \"#00ff00\"
              (row :width 20 :height 20 :on-click '(new-tab))))"
        );
        assert_eq!(colors_in(&node), [OF_THE_ROW], "{kind}");
    }
}

#[test]
fn a_place_under_the_end_of_a_scroll_moves_up_until_its_line_ends_there() {
    let node = "(scroll
      (row :height 150)
      (row :height 20 :on-click '(new-tab))
      (row :height 90))";
    let [line, seen] = line_and_what_is_seen_after_scrolling(node, 0);
    assert_eq!([line.y, line.height], [72.0, 28.0]);
    assert_eq!(seen, Area::at_the_origin(SIZE));
}

#[test]
fn a_scroll_in_a_scroll_moves_first_and_the_one_around_it_then() {
    let node = "(scroll
      (row :height 80)
      (scroll :height 60
        (row :height 100)
        (row :height 20 :on-click '(new-tab))
        (row :height 10)))";
    let [line, seen] = line_and_what_is_seen_after_scrolling(node, 0);
    assert_eq!([line.y, line.height], [72.0, 28.0]);
    assert_eq!([seen.y, seen.height], [40.0, 60.0]);
}

#[test]
fn a_node_without_a_click_or_without_a_size_is_no_place() {
    let node = "(column
      (row :height 20 :on-secondary-click '(new-tab) (text \"a\"))
      (row :height 0 :on-click '(new-tab))
      (row :height 20 :label \"b\"))";
    let (plan, layout) = laid_out(node);
    assert_eq!(plan.places_to_press(&layout, PartName::Window), []);
}
