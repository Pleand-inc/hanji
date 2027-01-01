use std::iter;

use crate::definitions::Order;
use crate::drawn_shape::Shape;
use crate::layout::{Layout, NodePlace, Placed, Plan, Scrolled, Scrolls};
use crate::names::PartName;
use crate::pipe::shape::{Area, Color, Point};

const BLANK_INSIDE_THE_LINE: f32 = 2.0;
const THICKNESS_OF_THE_LINE: f32 = 2.0;
const ROOM_FOR_THE_LINE: f32 = BLANK_INSIDE_THE_LINE + THICKNESS_OF_THE_LINE;

fn with_room_for_the_line(area: Area) -> Area {
    Area {
        x: area.x - ROOM_FOR_THE_LINE,
        y: area.y - ROOM_FOR_THE_LINE,
        width: area.width + 2.0 * ROOM_FOR_THE_LINE,
        height: area.height + 2.0 * ROOM_FOR_THE_LINE,
    }
}

impl Plan {
    #[must_use]
    pub fn places_to_press(&self, layout: &Layout, part: PartName) -> Vec<Placed> {
        let takes_a_click =
            |place: NodePlace| self.node(place).is_some_and(|node| node.on_click.is_some());
        let placed = layout.placed.iter();
        placed
            .filter(|placed| placed.node.part == part && takes_a_click(placed.node))
            .filter(|placed| placed.area.width > 0.0 && placed.area.height > 0.0)
            .copied()
            .collect()
    }

    #[must_use]
    pub fn order_at(&self, layout: &Layout, (part, point): (PartName, Point)) -> Option<&Order> {
        let placed = self
            .takes_the_click_at(layout, point)
            .filter(|placed| placed.node.part == part)?;
        self.node(placed.node)?.on_click.as_ref()
    }

    #[must_use]
    pub fn place_that_runs(
        &self,
        layout: &Layout,
        (part, command): (PartName, &str),
    ) -> Option<Placed> {
        self.places_to_press(layout, part)
            .into_iter()
            .find(|placed| {
                self.node(placed.node)
                    .and_then(|node| node.on_click.as_ref())
                    .is_some_and(|order| order.runs_without_a_value(command))
            })
    }

    fn color_of_the_line(&self, place: NodePlace) -> Option<Color> {
        let tree = self.tree(place.part)?;
        iter::successors(Some(place.number), |number| tree.parent_of(*number))
            .find_map(|number| tree.node(number)?.style.focus_border)
    }

    fn scrolls_around(&self, layout: &Layout, place: NodePlace) -> Vec<Scrolled> {
        let parent_of = |number: usize| self.tree(place.part)?.parent_of(number);
        iter::successors(parent_of(place.number), |number| parent_of(*number))
            .filter_map(|number| layout.scroll_at(NodePlace { number, ..place }))
            .collect()
    }

    pub fn scroll_to_the_line(
        &self,
        (layout, scrolls): (&Layout, &mut Scrolls),
        placed: &Placed,
    ) -> bool {
        let around = self.scrolls_around(layout, placed.node);
        scrolls.show_through(&around, with_room_for_the_line(placed.area))
    }

    #[must_use]
    pub fn line_around(&self, layout: &Layout, (placed, color): (Placed, Color)) -> Option<Shape> {
        let radius = self.node(placed.node)?.style.radius;
        let around = self.scrolls_around(layout, placed.node);
        let seen = match around.first() {
            Some(scrolled) => scrolled.seen,
            None => layout.area_of_the_part(placed.node.part),
        };
        let line = Shape::Outline {
            area: with_room_for_the_line(placed.area),
            radius: radius + ROOM_FOR_THE_LINE,
            color: self.color_of_the_line(placed.node).unwrap_or(color),
            thickness: THICKNESS_OF_THE_LINE,
        };
        Some(Shape::Group {
            area: seen?,
            shapes: vec![line],
        })
    }
}
