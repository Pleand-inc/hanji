use hanji_protocol::numbers::TabNumber;

use crate::configuration::layout::{Axis, Layout, NodePlace, Placed, Plan, axis_of, common};
use crate::configuration::names::PartName;
use crate::configuration::tree::Node;
use crate::pipe::shape::{Area, Point};

const THICKNESS_OF_THE_LINE: f32 = 2.0;
const SMALLEST_PART_OUT_OF_VIEW: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grabbed {
    pub part: PartName,
    pub tab: TabNumber,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Beside {
    Before(TabNumber),
    After(TabNumber),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub line: Area,
    pub beside: Beside,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Up,
    Down,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Turn {
    pub way: Way,
    pub points: f32,
}

#[derive(Clone, PartialEq, Debug)]
struct Places {
    around: Area,
    axis: Axis,
    gap: f32,
    nodes: Vec<(TabNumber, Placed)>,
}

fn middle_of(axis: Axis, area: Area) -> f32 {
    axis.start_of(area) + axis.extent_of(area) / 2.0
}

fn end_of(axis: Axis, area: Area) -> f32 {
    axis.start_of(area) + axis.extent_of(area)
}

fn coordinate_of(axis: Axis, point: Point) -> f32 {
    match axis {
        Axis::Across => point.x,
        Axis::Down => point.y,
    }
}

fn is_whole_in_view(placed: &Placed) -> bool {
    placed.seen.is_some_and(|seen| {
        placed.area.height - seen.height < SMALLEST_PART_OUT_OF_VIEW
            && placed.area.width - seen.width < SMALLEST_PART_OUT_OF_VIEW
    })
}

impl Places {
    fn mark_at(&self, point: Point, dragged: TabNumber) -> Option<Mark> {
        if !self.around.holds(point) {
            return None;
        }
        let along = coordinate_of(self.axis, point);
        let before =
            |(_, placed): &&(TabNumber, Placed)| middle_of(self.axis, placed.area) <= along;
        let slot = self.nodes.iter().take_while(before).count();
        let next = self.nodes.get(slot);
        let last = slot.checked_sub(1).and_then(|place| self.nodes.get(place));
        if [next, last]
            .into_iter()
            .flatten()
            .any(|(tab, _)| *tab == dragged)
        {
            return None;
        }
        let beside = next
            .map(|(tab, _)| Beside::Before(*tab))
            .or_else(|| last.map(|(tab, _)| Beside::After(*tab)))?;
        let start_of_the_next = next.map(|(_, placed)| self.axis.start_of(placed.area));
        let end_of_the_last = last.map(|(_, placed)| end_of(self.axis, placed.area));
        let middle = match (end_of_the_last, start_of_the_next) {
            (Some(end), Some(start)) => f32::midpoint(end, start),
            (Some(end), None) => end + self.gap / 2.0,
            (None, Some(start)) => start - self.gap / 2.0,
            (None, None) => return None,
        };
        let (_, neighbour) = next.or(last)?;
        let across = self.axis.turned();
        let line = self.axis.area(
            (middle - THICKNESS_OF_THE_LINE / 2.0, THICKNESS_OF_THE_LINE),
            (
                across.start_of(neighbour.area),
                across.extent_of(neighbour.area),
            ),
        );
        Some(Mark {
            line: common(line, self.around)?,
            beside,
        })
    }

    fn turn_at(&self, point: Point) -> Option<Turn> {
        if self.axis == Axis::Across {
            return None;
        }
        let mut in_view = self
            .nodes
            .iter()
            .filter(|(_, placed)| placed.seen.is_some());
        let (_, first) = in_view.next()?;
        let last = in_view.next_back().map_or(first, |(_, placed)| placed);
        let (_, first_of_all) = self.nodes.first()?;
        let (_, last_of_all) = self.nodes.last()?;
        let of_one_row = |placed: &Placed| placed.area.height + self.gap;
        if last.is_seen_at(point) && !is_whole_in_view(last_of_all) {
            Some(Turn {
                way: Way::Down,
                points: of_one_row(last),
            })
        } else if first.is_seen_at(point) && !is_whole_in_view(first_of_all) {
            Some(Turn {
                way: Way::Up,
                points: -of_one_row(first),
            })
        } else {
            None
        }
    }
}

impl Plan {
    #[must_use]
    pub fn grabbed_at(&self, layout: &Layout, point: Point) -> Option<Grabbed> {
        let placed = self.innermost_at((layout, point), |node| node.moves_tab.is_some())?;
        Some(Grabbed {
            part: placed.node.part,
            tab: self.node(placed.node)?.moves_tab?,
        })
    }

    #[must_use]
    pub fn node_of_the(&self, grabbed: Grabbed, layout: &Layout) -> Option<Placed> {
        let is_it = |placed: &&Placed| {
            placed.node.part == grabbed.part
                && self
                    .node(placed.node)
                    .is_some_and(|node| node.moves_tab == Some(grabbed.tab))
        };
        layout.placed.iter().find(is_it).copied()
    }

    fn places_for(&self, grabbed: Grabbed, layout: &Layout) -> Option<Places> {
        let dragged = self.node_of_the(grabbed, layout)?.node;
        let mut nodes_around = layout.placed.iter();
        let around = nodes_around.find(|placed| self.children(placed.node).contains(&dragged))?;
        let node: &Node = self.node(around.node)?;
        let beside: Vec<NodePlace> = self.children(around.node);
        let nodes = beside.into_iter().filter_map(|place| {
            let tab = self.node(place)?.moves_tab?;
            let placed = layout.placed.iter().find(|placed| placed.node == place)?;
            Some((tab, *placed))
        });
        Some(Places {
            around: around.seen?,
            axis: axis_of(&node.kind),
            gap: node.style.gap,
            nodes: nodes.collect(),
        })
    }

    #[must_use]
    pub fn mark_of_the(&self, grabbed: Grabbed, (layout, point): (&Layout, Point)) -> Option<Mark> {
        self.places_for(grabbed, layout)?
            .mark_at(point, grabbed.tab)
    }

    #[must_use]
    pub fn turn_for_the(
        &self,
        grabbed: Grabbed,
        (layout, point): (&Layout, Point),
    ) -> Option<Turn> {
        self.places_for(grabbed, layout)?.turn_at(point)
    }
}

#[must_use]
pub fn place_from_1_beside(
    tabs: &[TabNumber],
    (moved, beside): (TabNumber, Beside),
) -> Option<u32> {
    let place_now = tabs.iter().position(|tab| *tab == moved)?;
    let mut others = tabs.iter().filter(|tab| **tab != moved);
    let place = match beside {
        Beside::Before(next) => others.position(|tab| *tab == next)?,
        Beside::After(last) => others.position(|tab| *tab == last)? + 1,
    };
    if place == place_now {
        return None;
    }
    u32::try_from(place + 1).ok()
}
