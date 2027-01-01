use std::collections::BTreeMap;

use hanji_protocol::numbers::TabNumber;

use crate::definitions::Order;
use crate::drawn_shape::{PlaceOfASample, Shape};
use crate::layout::{Layout, NodePlace, Placed, Plan};
use crate::names::PartName;
use crate::pipe::elements::{Element, ElementKind};
use crate::pipe::picture::{Field, TextLook};
use crate::pipe::shape::{Area, Color, Point};
use crate::tree::{Borders, Node, NodeKind, PlaceName, Style, TextOfANode};

const THICKNESS_OF_A_BORDER: f32 = 1.0;
const SQUARE_CORNERS: f32 = 0.0;

#[derive(Clone, PartialEq, Debug)]
pub struct ReadAloud {
    pub element: Element,
    pub order: Option<Order>,
    pub order_for_the_menu: Option<Order>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LooksPointedAt {
    Nothing,
    WhatIsAt(Point),
    WhatIsAtWithAPressOn(Point, NodePlace),
    Alone(NodePlace),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Touch {
    AtRest,
    UnderThePointer,
    Pressed,
}

impl LooksPointedAt {
    fn touch_of(self, (place, seen): (NodePlace, Area)) -> Touch {
        match self {
            Self::WhatIsAt(point) | Self::WhatIsAtWithAPressOn(point, _) if !seen.holds(point) => {
                Touch::AtRest
            }
            Self::WhatIsAtWithAPressOn(_, pressed) if pressed == place => Touch::Pressed,
            Self::WhatIsAt(_) | Self::WhatIsAtWithAPressOn(..) => Touch::UnderThePointer,
            Self::Alone(node) if node == place => Touch::UnderThePointer,
            Self::Alone(_) | Self::Nothing => Touch::AtRest,
        }
    }
}

fn background_of(style: &Style, touch: Touch) -> Option<Color> {
    let under_the_pointer = style.hover_background.or(style.background);
    match touch {
        Touch::AtRest => style.background,
        Touch::UnderThePointer => under_the_pointer,
        Touch::Pressed => style.pressed_background.or(under_the_pointer),
    }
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

fn shapes_of(node: &Node, area: Area, (touch, color): (Touch, Color)) -> Vec<Shape> {
    let style = &node.style;
    background_of(style, touch)
        .map(|color| fill(area, style.radius, color))
        .into_iter()
        .chain(shapes_on_the_ground(node, area, color))
        .collect()
}

fn shape_of_a_text(text: &TextOfANode, area: Area, color: Color) -> Shape {
    Shape::Text {
        area,
        look: TextLook {
            is_in_the_font_of_the_terminal: text.is_in_the_font_of_the_terminal,
            is_bold: text.is_bold,
            size: text.size,
        },
        align: text.align,
        color: text.color.unwrap_or(color),
        text: text.text.clone(),
    }
}

fn shapes_of_the_field(node: &Node, field: &Field) -> Vec<Shape> {
    let words_of_an_empty_field = match &node.kind {
        NodeKind::Text(text) if field.holds_nothing() && !text.text.is_empty() => {
            Some(shape_of_a_text(text, field.area, field.color))
        }
        NodeKind::Text(_)
        | NodeKind::Row
        | NodeKind::Column
        | NodeKind::Scroll
        | NodeKind::TurningSign { .. }
        | NodeKind::Place(_) => None,
    };
    words_of_an_empty_field
        .into_iter()
        .chain([Shape::Field(field.clone())])
        .collect()
}

pub(super) fn shapes_on_the_ground(node: &Node, area: Area, color: Color) -> Vec<Shape> {
    let style = &node.style;
    let mut shapes = Vec::new();
    match &node.kind {
        NodeKind::Text(text) => shapes.push(shape_of_a_text(text, area, color)),
        NodeKind::TurningSign { color: own, .. } => shapes.push(Shape::TurningSign {
            area,
            color: own.unwrap_or(color),
        }),
        NodeKind::Place(PlaceName::TerminalSample) => {
            shapes.push(Shape::TerminalSample(PlaceOfASample {
                area,
                radius: style.radius,
                padding: style.padding,
            }));
        }
        NodeKind::Row
        | NodeKind::Column
        | NodeKind::Scroll
        | NodeKind::Place(
            PlaceName::TabBar | PlaceName::AgentList | PlaceName::AgentTerminal | PlaceName::Drawer,
        ) => {}
    }
    shapes.extend(borders_of(area, &style.borders, style.radius));
    shapes
}

impl Plan {
    #[must_use]
    pub fn shapes(&self, layout: &Layout, (pointer, color): (Option<Point>, Color)) -> Vec<Shape> {
        let pointed_at = pointer.map_or(LooksPointedAt::Nothing, LooksPointedAt::WhatIsAt);
        self.shapes_with_a_field((&layout.placed, None), (pointed_at, color))
    }

    #[must_use]
    pub fn shapes_with_a_field(
        &self,
        (all_placed, field): (&[Placed], Option<&(NodePlace, Field)>),
        (pointed_at, color): (LooksPointedAt, Color),
    ) -> Vec<Shape> {
        let mut all = Vec::new();
        for placed in all_placed {
            let (Some(seen), Some(node)) = (placed.seen, self.node(placed.node)) else {
                continue;
            };
            let touch = pointed_at.touch_of((placed.node, seen));
            let shapes = match field {
                Some((place, field)) if *place == placed.node => shapes_of_the_field(node, field),
                Some(_) | None => shapes_of(node, placed.area, (touch, color)),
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
        match node.on_click.as_ref().or(node.on_secondary_click.as_ref()) {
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

    fn runs_a_command(node: &Node) -> bool {
        node.on_click.is_some() || node.on_secondary_click.is_some()
    }

    fn is_read(node: &Node) -> bool {
        Self::runs_a_command(node) || node.label.is_some() || matches!(node.kind, NodeKind::Text(_))
    }

    #[must_use]
    pub fn read_aloud(
        &self,
        layout: &Layout,
        (first_number, selected): (u32, Option<TabNumber>),
    ) -> Vec<ReadAloud> {
        let mut all = Vec::new();
        let mut covered: BTreeMap<PartName, Vec<usize>> = BTreeMap::new();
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
                        has_a_menu: false,
                        kind: ElementKind::List,
                    },
                    order: None,
                    order_for_the_menu: None,
                });
                continue;
            }
            let covered = covered.entry(place.part).or_default();
            let is_covered = covered.binary_search(&place.number).is_ok();
            if !Self::is_read(node) || (is_covered && !Self::runs_a_command(node)) {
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
                        has_a_menu: node.on_secondary_click.is_some(),
                        kind,
                    },
                    order: node.on_click.clone(),
                    order_for_the_menu: node.on_secondary_click.clone(),
                });
            }
        }
        all
    }

    #[must_use]
    pub fn innermost_at(
        &self,
        (layout, point): (&Layout, Point),
        is_wanted: impl Fn(&Node) -> bool,
    ) -> Option<Placed> {
        layout
            .placed
            .iter()
            .rfind(|placed| {
                placed.is_seen_at(point) && self.node(placed.node).is_some_and(&is_wanted)
            })
            .copied()
    }

    #[must_use]
    pub fn takes_the_click_at(&self, layout: &Layout, point: Point) -> Option<Placed> {
        self.innermost_at((layout, point), |node| node.on_click.is_some())
    }

    #[must_use]
    pub fn takes_the_secondary_click_at(&self, layout: &Layout, point: Point) -> Option<&Order> {
        let placed =
            self.innermost_at((layout, point), |node| node.on_secondary_click.is_some())?;
        self.node(placed.node)?.on_secondary_click.as_ref()
    }
}
