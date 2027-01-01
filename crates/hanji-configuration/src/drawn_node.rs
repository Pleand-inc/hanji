use crate::drawn_shape::Shape;
use crate::layout::{Layout, Placed, Plan};
use crate::pipe::shape::{Area, Color};
use crate::shapes::shapes_on_the_ground;
use crate::terminal::colors::Colors;
use crate::tree::{Node, PlaceName};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Ground {
    pub radius: f32,
    pub at_rest: Option<Color>,
    pub under_the_pointer: Option<Color>,
    pub pressed: Option<Color>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct DrawnNode {
    pub area: Area,
    pub label: Option<String>,
    pub takes_a_click: bool,
    pub ground: Ground,
    pub shapes: Vec<Shape>,
    pub inside: Vec<DrawnNode>,
}

fn ground_of(node: &Node, colors: &Colors) -> Ground {
    let of_a_terminal = match node.place() {
        Some(PlaceName::AgentTerminal | PlaceName::Drawer | PlaceName::TerminalSample) => {
            Some(colors.background.opaque())
        }
        Some(PlaceName::TabBar | PlaceName::AgentList) | None => None,
    };
    Ground {
        radius: node.style.radius,
        at_rest: of_a_terminal.or(node.style.background),
        under_the_pointer: node.style.hover_background,
        pressed: node.style.pressed_background,
    }
}

impl Plan {
    #[must_use]
    pub fn drawn_node(&self, layout: &Layout, colors: &Colors) -> Option<DrawnNode> {
        self.next_drawn_node(&mut layout.placed.iter().copied(), colors)
    }

    fn next_drawn_node(
        &self,
        left: &mut impl Iterator<Item = Placed>,
        colors: &Colors,
    ) -> Option<DrawnNode> {
        let Placed { node, area, seen } = left.next()?;
        let children = self.children(node).into_iter();
        let inside = children
            .filter_map(|_| self.next_drawn_node(left, colors))
            .collect();
        let node = self.node(node)?;
        seen.map(|_| DrawnNode {
            area,
            label: node.label.clone(),
            takes_a_click: node.on_click.is_some(),
            ground: ground_of(node, colors),
            shapes: shapes_on_the_ground(node, area, colors.text.opaque()),
            inside,
        })
    }
}
