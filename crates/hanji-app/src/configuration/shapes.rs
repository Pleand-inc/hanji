use hanji_protocol::numbers::TabNumber;

use crate::configuration::definitions::Order;
use crate::configuration::layout::{Layout, NodePlace, Placed, Plan};
use crate::configuration::names::PartName;
use crate::configuration::tree::{Borders, Node, NodeKind, PlaceName};
use crate::drawing::scene::Shape;
use crate::pipe::elements::{Element, ElementKind};
use crate::pipe::picture::{Field, TextLook};
use crate::pipe::shape::{Area, Color, Point};

const THICKNESS_OF_A_BORDER: f32 = 1.0;
const SQUARE_CORNERS: f32 = 0.0;

#[derive(Clone, PartialEq, Debug)]
pub struct ReadAloud {
    pub element: Element,
    pub order: Option<Order>,
}

fn fill(area: Area, radius: f32, color: Color) -> Shape {
    Shape::Fill {
        area,
        radius,
        color,
    }
}

fn borders_of(area: Area, borders: &Borders, radius: f32) -> Vec<Shape> {
    let row = Area {
        height: THICKNESS_OF_A_BORDER,
        ..area
    };
    let column = Area {
        width: THICKNESS_OF_A_BORDER,
        ..area
    };
    let lowest = Area {
        y: area.y + area.height - THICKNESS_OF_A_BORDER,
        ..row
    };
    let last = Area {
        x: area.x + area.width - THICKNESS_OF_A_BORDER,
        ..column
    };
    let around = borders.around.map(|color| Shape::Outline {
        area,
        radius,
        color,
        thickness: THICKNESS_OF_A_BORDER,
    });
    let edges = [
        (borders.top, row),
        (borders.bottom, lowest),
        (borders.left, column),
        (borders.right, last),
    ];
    let lines = edges
        .into_iter()
        .filter_map(|(color, line)| Some(fill(line, SQUARE_CORNERS, color?)));
    around.into_iter().chain(lines).collect()
}

fn shapes_of(node: &Node, area: Area, (is_under_the_pointer, color): (bool, Color)) -> Vec<Shape> {
    let style = &node.style;
    let hovered = style.hover_background.filter(|_| is_under_the_pointer);
    let background = hovered.or(style.background);
    background
        .map(|color| fill(area, style.radius, color))
        .into_iter()
        .chain(shapes_on_the_ground(node, area, color))
        .collect()
}

pub(super) fn shapes_on_the_ground(node: &Node, area: Area, color: Color) -> Vec<Shape> {
    let style = &node.style;
    let mut shapes = Vec::new();
    match &node.kind {
        NodeKind::Text(text) => shapes.push(Shape::Text {
            area,
            look: TextLook {
                is_in_the_font_of_the_terminal: text.is_in_the_font_of_the_terminal,
                is_bold: text.is_bold,
                size: text.size,
            },
            color: text.color.unwrap_or(color),
            text: text.text.clone(),
        }),
        NodeKind::TurningSign { color: own, .. } => shapes.push(Shape::TurningSign {
            area,
            color: own.unwrap_or(color),
        }),
        NodeKind::Row | NodeKind::Column | NodeKind::Scroll | NodeKind::Place(_) => {}
    }
    shapes.extend(borders_of(area, &style.borders, style.radius));
    shapes
}

impl Plan {
    #[must_use]
    pub fn shapes(&self, layout: &Layout, (pointer, color): (Option<Point>, Color)) -> Vec<Shape> {
        self.shapes_with_a_field((layout, None), (pointer, color))
    }

    #[must_use]
    pub fn shapes_with_a_field(
        &self,
        (layout, field): (&Layout, Option<&(NodePlace, Field)>),
        (pointer, color): (Option<Point>, Color),
    ) -> Vec<Shape> {
        let mut all = Vec::new();
        for placed in &layout.placed {
            let (Some(seen), Some(node)) = (placed.seen, self.node(placed.node)) else {
                continue;
            };
            let is_under_the_pointer = pointer.is_some_and(|point| seen.holds(point));
            let shapes = match field {
                Some((place, field)) if *place == placed.node => vec![Shape::Field(field.clone())],
                Some(_) | None => shapes_of(node, placed.area, (is_under_the_pointer, color)),
            };
            if seen == placed.area {
                all.extend(shapes);
            } else if !shapes.is_empty() {
                all.push(Shape::Group { area: seen, shapes });
            }
        }
        all
    }

    fn texts_below(&self, place: NodePlace) -> Vec<&str> {
        let Some(tree) = self.tree(place.part) else {
            return Vec::new();
        };
        let below = tree.with_all_below(place.number).into_iter();
        below
            .filter_map(|number| match &tree.node(number)?.kind {
                NodeKind::Text(text) => Some(text.text.as_str()),
                NodeKind::Row
                | NodeKind::Column
                | NodeKind::Scroll
                | NodeKind::TurningSign { .. }
                | NodeKind::Place(_) => None,
            })
            .filter(|text| !text.is_empty())
            .collect()
    }

    fn name_of(&self, place: NodePlace, node: &Node) -> String {
        if let Some(label) = &node.label {
            return label.clone();
        }
        let texts = self.texts_below(place).join(" ");
        match &node.on_click {
            Some(order) if texts.is_empty() => order.command.clone(),
            Some(_) | None => texts,
        }
    }

    fn holds_the_name_of(&self, place: NodePlace, tab: Option<TabNumber>) -> bool {
        self.tree(place.part).is_some_and(|tree| {
            let mut below = tree.with_all_below(place.number).into_iter();
            tab.is_some()
                && below.any(|number| tree.node(number).is_some_and(|node| node.name_of() == tab))
        })
    }

    fn is_read(node: &Node) -> bool {
        node.on_click.is_some() || node.label.is_some() || matches!(node.kind, NodeKind::Text(_))
    }

    #[must_use]
    pub fn read_aloud(
        &self,
        layout: &Layout,
        (first_number, selected): (u32, Option<TabNumber>),
    ) -> Vec<ReadAloud> {
        let mut all = Vec::new();
        let mut covered: [Vec<usize>; 3] = Default::default();
        let mut list = None;
        for (number, placed) in (first_number..).zip(&layout.placed) {
            let (Some(area), Some(node)) = (placed.seen, self.node(placed.node)) else {
                continue;
            };
            let place = placed.node;
            if node.place() == Some(PlaceName::AgentList) {
                list = Some(number);
                all.push(ReadAloud {
                    element: Element {
                        number,
                        list: None,
                        area,
                        label: String::new(),
                        kind: ElementKind::List,
                    },
                    order: None,
                });
                continue;
            }
            let [of_the_window, of_the_tab_bar, of_the_list] = &mut covered;
            let covered = match place.part {
                PartName::Window => of_the_window,
                PartName::TabBar => of_the_tab_bar,
                PartName::AgentList => of_the_list,
            };
            let is_covered = covered.binary_search(&place.number).is_ok();
            if !Self::is_read(node) || (is_covered && node.on_click.is_none()) {
                continue;
            }
            if !is_covered && let Some(tree) = self.tree(place.part) {
                covered.extend(tree.with_all_below(place.number));
            }
            let list = list.filter(|_| place.part == PartName::AgentList);
            let kind = match (&node.on_click, list) {
                (Some(_), Some(_)) => ElementKind::EntryOfAList {
                    is_selected: self.holds_the_name_of(place, selected),
                },
                (Some(_), None) => ElementKind::Button,
                (None, _) => ElementKind::Text,
            };
            let label = self.name_of(place, node);
            if !label.is_empty() {
                all.push(ReadAloud {
                    element: Element {
                        number,
                        list,
                        area,
                        label,
                        kind,
                    },
                    order: node.on_click.clone(),
                });
            }
        }
        all
    }

    #[must_use]
    pub fn takes_the_click_at(&self, layout: &Layout, point: Point) -> Option<Placed> {
        layout
            .placed
            .iter()
            .rfind(|placed| {
                placed.is_seen_at(point)
                    && self
                        .node(placed.node)
                        .is_some_and(|node| node.on_click.is_some())
            })
            .copied()
    }
}
