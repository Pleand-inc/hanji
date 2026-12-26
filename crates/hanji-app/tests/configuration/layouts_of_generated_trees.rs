#![cfg(test)]

use hanji_configuration::layout::{Layout, NodePlace, Placed, Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::tree::{PlaceName, Tree, Trees};

use crate::generated_trees::Generator;
use crate::world::{LINES, works};

const TREES: u64 = 200;
const LOST_BY_ROUNDING: f32 = 0.05;
const CELL: Size = Size {
    width: 10.0,
    height: 20.0,
};
const WINDOWS: [Size; 3] = [
    Size {
        width: 90.0,
        height: 60.0,
    },
    Size {
        width: 480.0,
        height: 320.0,
    },
    Size {
        width: 1_733.0,
        height: 977.0,
    },
];

fn plans_of(parts: &str) -> Vec<Plan> {
    let trees: Trees = works(parts).drawing.trees.clone();
    let mut plans = Vec::new();
    for size in WINDOWS {
        for is_the_drawer_open in [false, true] {
            plans.push(Plan {
                trees: trees.clone(),
                size,
                is_the_drawer_open,
                lines: LINES,
            });
        }
    }
    plans
}

fn children_of((plan, layout): (&Plan, &Layout), placed: &Placed) -> Vec<Placed> {
    let node = plan.node(placed.node).unwrap();
    let part = node.place().and_then(PlaceName::part);
    let is_a_child = |other: &&Placed| match part {
        Some(part) => {
            let number = Tree::ROOT;
            other.node == NodePlace { part, number }
        }
        None => other.node.part == placed.node.part && node.children.contains(&other.node.number),
    };
    layout.placed.iter().filter(is_a_child).copied().collect()
}

fn holds_a_point(area: Area) -> bool {
    area.width > LOST_BY_ROUNDING && area.height > LOST_BY_ROUNDING
}

fn overlap(one: Area, other: Area) -> bool {
    let shared = |(start, extent): (f32, f32), (other_start, other_extent): (f32, f32)| {
        (start + extent).min(other_start + other_extent) - start.max(other_start)
    };
    shared((one.x, one.width), (other.x, other.width)) > LOST_BY_ROUNDING
        && shared((one.y, one.height), (other.y, other.height)) > LOST_BY_ROUNDING
}

fn is_inside(inner: Area, outer: Area) -> bool {
    inner.x >= outer.x - LOST_BY_ROUNDING
        && inner.y >= outer.y - LOST_BY_ROUNDING
        && inner.x + inner.width <= outer.x + outer.width + LOST_BY_ROUNDING
        && inner.y + inner.height <= outer.y + outer.height + LOST_BY_ROUNDING
}

fn count_of_neighbours_without_an_overlap((plan, layout): (&Plan, &Layout)) -> usize {
    let mut count = 0;
    for placed in &layout.placed {
        let children = children_of((plan, layout), placed);
        for (place, one) in children.iter().enumerate() {
            for other in children.iter().skip(place + 1) {
                assert!(!overlap(one.area, other.area), "{one:?} and {other:?}");
                count += 1;
            }
        }
    }
    count
}

fn assert_that_nothing_is_seen_outside_a_node((plan, layout): (&Plan, &Layout)) {
    let window = Area::at_the_origin(plan.size);
    for placed in &layout.placed {
        for child in children_of((plan, layout), placed) {
            let Some(seen) = child.seen else {
                continue;
            };
            let around = placed.seen.unwrap();
            for outer in [child.area, placed.area, around, window] {
                assert!(is_inside(seen, outer), "{child:?} in {placed:?}");
            }
        }
    }
}

fn count_of_children_inside_their_node((plan, layout): (&Plan, &Layout)) -> usize {
    let mut count = 0;
    for placed in &layout.placed {
        for child in children_of((plan, layout), placed) {
            if holds_a_point(child.area) {
                assert!(
                    is_inside(child.area, placed.area),
                    "{child:?} in {placed:?}"
                );
                count += 1;
            }
        }
    }
    count
}

fn after_turns_of_the_wheel(plan: &Plan, cell: Option<Size>) -> Layout {
    let mut scrolls = Scrolls::default();
    let mut layout = plan.layout_with_the_cells(&scrolls, cell);
    for part in [0.2, 0.5, 0.8] {
        let point = Point {
            x: plan.size.width * part,
            y: plan.size.height * part,
        };
        scrolls.turn(&layout, (point, 35.0));
        layout = plan.layout_with_the_cells(&scrolls, cell);
    }
    layout
}

#[test]
fn neighbours_of_any_sizes_do_not_overlap_and_are_seen_inside_their_node() {
    let mut neighbours = 0;
    for seed in 0..TREES {
        let parts = Generator::of(seed).parts_with_any_sizes();
        println!("seed {seed}\n{parts}");
        for plan in plans_of(&parts) {
            for cell in [None, Some(CELL)] {
                let at_the_start = plan.layout_with_the_cells(&Scrolls::default(), cell);
                for layout in [at_the_start, after_turns_of_the_wheel(&plan, cell)] {
                    neighbours += count_of_neighbours_without_an_overlap((&plan, &layout));
                    assert_that_nothing_is_seen_outside_a_node((&plan, &layout));
                }
            }
        }
    }
    assert!(neighbours > 0);
}

#[test]
fn children_whose_sizes_fit_do_not_overlap_and_lie_inside_their_node() {
    let mut neighbours = 0;
    let mut children = 0;
    for seed in 0..TREES {
        let parts = Generator::of(seed).parts_whose_children_fit();
        println!("seed {seed}\n{parts}");
        for plan in plans_of(&parts) {
            for cell in [None, Some(CELL)] {
                let layout = plan.layout_with_the_cells(&Scrolls::default(), cell);
                neighbours += count_of_neighbours_without_an_overlap((&plan, &layout));
                children += count_of_children_inside_their_node((&plan, &layout));
            }
        }
    }
    assert!(neighbours > 0 && children > 0);
}
