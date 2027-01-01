#![cfg(test)]

use hanji_catalog::examples::BuiltExamples;
use hanji_configuration::definitions::Order;
use hanji_configuration::layout::{Plan, Scrolls};
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Node, NodeKind, TextOfANode};
use hanji_lisp::Data;

use crate::world::{shipped, with_more};

pub const NAME_OF_THE_EXAMPLE: &str = "시험";
pub const KEY_OF_A_NEW_TAB: &str = if cfg!(windows) {
    "Ctrl+Shift+T"
} else {
    "⌘T"
};
pub const KEY_OF_THE_SETTINGS: &str = if cfg!(windows) {
    "Ctrl+Shift+,"
} else {
    "⌘,"
};
pub const KEY_OF_THE_NEXT_TO_CHECK: &str = if cfg!(windows) {
    "Ctrl+Alt+Shift+U"
} else {
    "⇧⌘U"
};
const MOST_POINTS_LOST_BY_ROUNDING: f32 = 0.01;

#[derive(Clone, PartialEq, Debug)]
pub struct Drawn {
    pub node: Node,
    pub area: Area,
}

impl Drawn {
    pub fn text(&self) -> TextOfANode {
        let NodeKind::Text(text) = &self.node.kind else {
            panic!("{self:?} is no text");
        };
        text.clone()
    }

    pub fn middle_of_the_height(&self) -> f32 {
        self.area.y + self.area.height / 2.0
    }
}

pub fn with_the_node(shipped: Shipped, node: &str, (width, height): (u16, u16)) -> Shipped {
    let example = format!(
        "(define-example \"{NAME_OF_THE_EXAMPLE}\" :width {width} :height {height}
           (lambda (appearance) (let ((look (look-in appearance))) {node})))"
    );
    with_more(shipped, "examples.scm", &example)
}

pub fn shipped_with_the_node(node: &str, size: (u16, u16)) -> Shipped {
    with_the_node(shipped(), node, size)
}

pub fn plan_in(shipped: &Shipped, name: &str, appearance: Appearance) -> Plan {
    let examples = BuiltExamples::of(shipped).unwrap();
    examples.named(name, appearance).unwrap().plan.clone()
}

pub fn drawn_in(plan: &Plan) -> Vec<Drawn> {
    let placed = plan.layout(&Scrolls::default()).placed.into_iter();
    placed
        .map(|placed| Drawn {
            node: plan.node(placed.node).unwrap().clone(),
            area: placed.area,
        })
        .collect()
}

pub fn drawn(node: &str, size: (u16, u16), appearance: Appearance) -> Vec<Drawn> {
    let shipped = shipped_with_the_node(node, size);
    drawn_in(&plan_in(&shipped, NAME_OF_THE_EXAMPLE, appearance))
}

fn end_of_the_first_tree(drawn: &[Drawn]) -> usize {
    let mut end = 0;
    let mut left = 1;
    while left > 0 {
        left = left - 1 + drawn[end].node.children.len();
        end += 1;
    }
    end
}

pub fn children_of(drawn: &[Drawn]) -> Vec<&[Drawn]> {
    let mut children = Vec::new();
    let mut below = &drawn[1..];
    for _ in &drawn[0].node.children {
        let (child, after) = below.split_at(end_of_the_first_tree(below));
        children.push(child);
        below = after;
    }
    children
}

pub fn color(written: u32) -> Color {
    let [_, red, green, blue] = written.to_be_bytes();
    Color {
        red,
        green,
        blue,
        alpha: u8::MAX,
    }
}

pub fn area((x, y): (f32, f32), (width, height): (f32, f32)) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

pub fn order(command: &str, tab: Option<i64>) -> Order {
    Order {
        command: command.to_owned(),
        arguments: tab.map(Data::Integer).into_iter().collect(),
    }
}

pub fn assert_near(points: f32, wanted: f32) {
    assert!(
        (points - wanted).abs() < MOST_POINTS_LOST_BY_ROUNDING,
        "{points} is not {wanted}"
    );
}
