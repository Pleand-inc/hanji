mod terminals;

use hanji_protocol::numbers::TabNumber;

use crate::layout::terminals::SizedChildren;
use crate::names::PartName;
use crate::pipe::shape::{Area, Point, Size};
use crate::tree::{Align, Length, Node, NodeKind, PlaceName, Style, TextOfANode, Tree, Trees};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct LinesOfOnePoint {
    pub of_macos: f32,
    pub of_the_terminal: f32,
}

const UNITS_OF_ONE_POINT: f32 = 2_048.0;
const UNITS_OF_A_LINE_OF_THE_SYSTEM_FONT: f32 = 2_412.0;
const UNITS_OF_A_LINE_OF_MENLO: f32 = 2_384.0;

impl LinesOfOnePoint {
    pub const OF_THE_SYSTEM_FONT_AND_MENLO: Self = Self {
        of_macos: UNITS_OF_A_LINE_OF_THE_SYSTEM_FONT / UNITS_OF_ONE_POINT,
        of_the_terminal: UNITS_OF_A_LINE_OF_MENLO / UNITS_OF_ONE_POINT,
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NodePlace {
    pub part: PartName,
    pub number: usize,
}

const PARTS_WITH_A_FIELD: [PartName; 2] = [PartName::FindBar, PartName::CommandPalette];

fn root_in(part: PartName) -> NodePlace {
    NodePlace {
        part,
        number: Tree::ROOT,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub node: NodePlace,
    pub area: Area,
    pub seen: Option<Area>,
}

impl Placed {
    #[must_use]
    pub fn is_seen_at(&self, point: Point) -> bool {
        self.seen.is_some_and(|seen| seen.holds(point))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ScrollPlace {
    part: PartName,
    scrolls_before_it: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Scrolled {
    node: NodePlace,
    area: Area,
    place: ScrollPlace,
    pub(crate) seen: Option<Area>,
    offset: f32,
    most: f32,
}

impl Scrolled {
    fn reaches(&self, area: Area) -> bool {
        let top = self.area.y - self.offset;
        let bottom = self.area.y + self.area.height + self.most - self.offset;
        let middle = area.x + area.width / 2.0;
        self.area.x <= middle
            && middle <= self.area.x + self.area.width
            && top <= area.y
            && area.y <= bottom
    }

    fn turn_that_shows(&self, area: Area) -> Option<f32> {
        let above = self.area.y - area.y;
        let below = area.y + area.height - self.area.y - self.area.height;
        if above > 0.0 {
            Some(-above)
        } else {
            (below > 0.0).then(|| below.min(-above))
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layout {
    pub placed: Vec<Placed>,
    scrolled: Vec<Scrolled>,
}

impl Layout {
    #[must_use]
    pub fn placed_in(&self, is_wanted: impl Fn(PartName) -> bool) -> Vec<Placed> {
        let placed = self.placed.iter();
        placed
            .filter(|placed| is_wanted(placed.node.part))
            .copied()
            .collect()
    }

    #[must_use]
    pub fn area_of_the_part(&self, wanted: PartName) -> Option<Area> {
        let placed = self.placed_in(|part| part == wanted);
        placed.first().map(|root| root.area)
    }

    pub(crate) fn scroll_at(&self, node: NodePlace) -> Option<Scrolled> {
        let mut scrolled = self.scrolled.iter();
        scrolled.find(|scrolled| scrolled.node == node).copied()
    }

    pub fn hide_every_node(&mut self) {
        for placed in &mut self.placed {
            placed.seen = None;
        }
        for scrolled in &mut self.scrolled {
            scrolled.seen = None;
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Scrolls {
    offsets: Vec<(ScrollPlace, f32)>,
}

impl Scrolls {
    fn offset_at(&self, place: ScrollPlace) -> f32 {
        self.offsets
            .iter()
            .find(|(held, _)| *held == place)
            .map_or(0.0, |(_, offset)| *offset)
    }

    pub fn turn(&mut self, layout: &Layout, (point, down): (Point, f32)) -> bool {
        let under = layout
            .scrolled
            .iter()
            .rfind(|scrolled| scrolled.seen.is_some_and(|seen| seen.holds(point)));
        let Some(scrolled) = under else {
            return false;
        };
        self.put(scrolled, scrolled.offset + down);
        true
    }

    pub fn turn_in_the_part(
        &mut self,
        layout: &Layout,
        (part, point, down): (PartName, Point, f32),
    ) -> bool {
        let of_the_part = || {
            let scrolled = layout.scrolled.iter();
            scrolled.filter(|scrolled| scrolled.node.part == part)
        };
        let under = of_the_part()
            .rfind(|scrolled| scrolled.seen.is_some_and(|seen| seen.holds(point)))
            .or_else(|| of_the_part().next());
        let Some(scrolled) = under else {
            return false;
        };
        self.put(scrolled, scrolled.offset + down);
        true
    }

    pub fn go_to_the_start_of(&mut self, part: PartName) {
        self.offsets.retain(|(place, _)| place.part != part);
    }

    fn put(&mut self, scrolled: &Scrolled, offset: f32) {
        self.offsets.retain(|(place, _)| *place != scrolled.place);
        let offset = offset.clamp(0.0, scrolled.most);
        self.offsets.push((scrolled.place, offset));
    }

    pub fn show(&mut self, layout: &Layout, placed: &Placed) -> bool {
        let around = layout.scrolled.iter().rfind(|scrolled| {
            scrolled.node.part == placed.node.part && scrolled.reaches(placed.area)
        });
        around.is_some_and(|scrolled| self.show_through(&[*scrolled], placed.area))
    }

    pub(crate) fn show_through(&mut self, from_the_innermost: &[Scrolled], wanted: Area) -> bool {
        let mut area = wanted;
        let mut is_turned = false;
        for scrolled in from_the_innermost {
            if let Some(down) = scrolled.turn_that_shows(area) {
                self.put(scrolled, scrolled.offset + down);
                area.y -= self.offset_at(scrolled.place) - scrolled.offset;
                is_turned = true;
            }
        }
        is_turned
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Axis {
    Across,
    Down,
}

impl Axis {
    pub(super) fn turned(self) -> Self {
        match self {
            Self::Across => Self::Down,
            Self::Down => Self::Across,
        }
    }

    pub(super) fn start_of(self, area: Area) -> f32 {
        match self {
            Self::Across => area.x,
            Self::Down => area.y,
        }
    }

    pub(super) fn extent_of(self, area: Area) -> f32 {
        match self {
            Self::Across => area.width,
            Self::Down => area.height,
        }
    }

    fn length_in(self, style: &Style) -> Option<Length> {
        match self {
            Self::Across => style.width,
            Self::Down => style.height,
        }
    }

    pub(super) fn area(self, along: (f32, f32), beside: (f32, f32)) -> Area {
        let ((x, width), (y, height)) = match self {
            Self::Across => (along, beside),
            Self::Down => (beside, along),
        };
        Area {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct FitsItsChildren {
    across: bool,
    down: bool,
}

impl FitsItsChildren {
    fn is_so_in(self, axis: Axis) -> bool {
        match axis {
            Axis::Across => self.across,
            Axis::Down => self.down,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Room {
    area: Area,
    fits: FitsItsChildren,
}

impl Room {
    fn points_in(self, axis: Axis, style: &Style) -> Option<f32> {
        let around = (!self.fits.is_so_in(axis)).then(|| axis.extent_of(self.area));
        axis.length_in(style)
            .and_then(|length| points_in(length, around))
    }
}

pub(super) fn axis_of(kind: &NodeKind) -> Axis {
    if *kind == NodeKind::Row {
        Axis::Across
    } else {
        Axis::Down
    }
}

fn root_of(part: PartName, whole: Area) -> Placed {
    Placed {
        node: NodePlace {
            part,
            number: Tree::ROOT,
        },
        area: whole,
        seen: Some(whole),
    }
}

fn gaps_between(children: usize, gap: f32) -> f32 {
    let gaps = u16::try_from(children.saturating_sub(1)).unwrap_or(u16::MAX);
    f32::from(gaps) * gap
}

fn inside(area: Area, blank: f32) -> Area {
    Area {
        x: area.x + blank,
        y: area.y + blank,
        width: (area.width - 2.0 * blank).max(0.0),
        height: (area.height - 2.0 * blank).max(0.0),
    }
}

pub(super) fn common(one: Area, other: Area) -> Option<Area> {
    let x = one.x.max(other.x);
    let y = one.y.max(other.y);
    let width = (one.x + one.width).min(other.x + other.width) - x;
    let height = (one.y + one.height).min(other.y + other.height) - y;
    (width > 0.0 && height > 0.0).then_some(Area {
        x,
        y,
        width,
        height,
    })
}

fn points_in(length: Length, around: Option<f32>) -> Option<f32> {
    match length {
        Length::Points(points) => Some(points),
        Length::Percent(percent) => around.map(|around| around * percent / 100.0),
        Length::AtMost(points) => Some(around.map_or(points, |around| around.min(points))),
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    pub trees: Trees,
    pub size: Size,
    pub is_the_drawer_open: bool,
    pub lines: LinesOfOnePoint,
}

impl Plan {
    #[must_use]
    pub fn tree(&self, part: PartName) -> Option<&Tree> {
        self.trees.of(part)
    }

    #[must_use]
    pub fn node(&self, place: NodePlace) -> Option<&Node> {
        self.tree(place.part)?.node(place.number)
    }

    #[must_use]
    pub fn height_of_a_line(&self, text: &TextOfANode) -> f32 {
        let of_one_point = if text.is_in_the_font_of_the_terminal {
            self.lines.of_the_terminal
        } else {
            self.lines.of_macos
        };
        text.size * of_one_point
    }

    fn takes_room(&self, place: NodePlace) -> bool {
        let is_the_drawer = self
            .node(place)
            .is_some_and(|node| node.place() == Some(PlaceName::Drawer));
        self.is_the_drawer_open || !is_the_drawer
    }

    pub(super) fn children(&self, place: NodePlace) -> Vec<NodePlace> {
        let Some(node) = self.node(place) else {
            return Vec::new();
        };
        if let Some(part) = node.place().and_then(PlaceName::part) {
            let root = self.tree(part).map(|_| NodePlace {
                part,
                number: Tree::ROOT,
            });
            return root.into_iter().collect();
        }
        let children = node.children.iter().map(|number| NodePlace {
            number: *number,
            ..place
        });
        children.filter(|child| self.takes_room(*child)).collect()
    }

    fn size_of_the_children(&self, place: NodePlace, axis: Axis) -> Option<f32> {
        let node = self.node(place)?;
        let children = self.children(place);
        let sizes = children.iter().map(|child| self.wanted(*child, axis));
        let size = if axis_of(&node.kind) == axis {
            sizes.sum::<Option<f32>>()? + gaps_between(children.len(), node.style.gap)
        } else {
            sizes
                .collect::<Option<Vec<f32>>>()?
                .into_iter()
                .fold(0.0, f32::max)
        };
        Some(size + 2.0 * node.style.padding)
    }

    fn natural(&self, place: NodePlace, axis: Axis) -> Option<f32> {
        match &self.node(place)?.kind {
            NodeKind::Text(text) => match axis {
                Axis::Across => None,
                Axis::Down => Some(self.height_of_a_line(text)),
            },
            NodeKind::TurningSign { size, .. } => Some(*size),
            NodeKind::Place(
                PlaceName::AgentTerminal | PlaceName::Drawer | PlaceName::TerminalSample,
            ) => None,
            NodeKind::Row
            | NodeKind::Column
            | NodeKind::Scroll
            | NodeKind::Place(PlaceName::TabBar | PlaceName::AgentList) => {
                self.size_of_the_children(place, axis)
            }
        }
    }

    fn wanted(&self, place: NodePlace, axis: Axis) -> Option<f32> {
        axis.length_in(&self.node(place)?.style)
            .and_then(|length| points_in(length, None))
            .or_else(|| self.natural(place, axis))
    }

    fn fits_its_children(
        &self,
        (place, axis): (NodePlace, Axis),
        (around, fits): (NodePlace, FitsItsChildren),
    ) -> bool {
        let (Some(node), Some(around)) = (self.node(place), self.node(around)) else {
            return false;
        };
        let is_so_around = fits.is_so_in(axis);
        let has_a_size = match axis.length_in(&node.style) {
            Some(Length::Points(_) | Length::AtMost(_)) => true,
            Some(Length::Percent(_)) => !is_so_around,
            None => false,
        };
        let follows_the_node_around = if around.place().is_some() {
            true
        } else if axis_of(&around.kind) == axis {
            node.style.grow.is_some()
        } else {
            around.style.align == Align::Stretch
        };
        !has_a_size
            && (is_so_around || !follows_the_node_around)
            && self.natural(place, axis).is_some()
    }

    fn base_and_share(&self, place: NodePlace, (axis, room): (Axis, Room)) -> (f32, f32) {
        let Some(node) = self.node(place) else {
            return (0.0, 0.0);
        };
        let share = node.style.grow;
        let base = room.points_in(axis, &node.style).or_else(|| {
            if share.is_some() {
                Some(0.0)
            } else {
                self.natural(place, axis)
            }
        });
        let share_without_one = if base.is_none() { 1.0 } else { 0.0 };
        (base.unwrap_or_default(), share.unwrap_or(share_without_one))
    }

    fn across_the_direction(
        &self,
        (place, align): (NodePlace, Align),
        (axis, around): (Axis, Room),
    ) -> (f32, f32) {
        let (start, room) = (axis.start_of(around.area), axis.extent_of(around.area));
        let Some(node) = self.node(place) else {
            return (start, 0.0);
        };
        let keeps_its_size = matches!(node.kind, NodeKind::Text(_) | NodeKind::TurningSign { .. });
        let given = around.points_in(axis, &node.style);
        let size = given.unwrap_or_else(|| {
            if align == Align::Stretch && !keeps_its_size {
                room
            } else {
                self.natural(place, axis).unwrap_or(room)
            }
        });
        let left_over = (room - size).max(0.0);
        let before = match align {
            Align::Start | Align::Stretch => 0.0,
            Align::Center => left_over / 2.0,
            Align::End => left_over,
        };
        (start + before, size)
    }

    fn areas_of_the_children(
        &self,
        (placed, fits): (&Placed, FitsItsChildren),
        cell: Option<Size>,
    ) -> Vec<(NodePlace, Area)> {
        let Some(node) = self.node(placed.node) else {
            return Vec::new();
        };
        let children = self.children(placed.node);
        if node.place().is_some() {
            let whole = |child: NodePlace| (child, placed.area);
            return children.into_iter().map(whole).collect();
        }
        let axis = axis_of(&node.kind);
        let is_too_small = cell.is_some_and(|cell| {
            let extent = axis.extent_of(inside(placed.area, node.style.padding))
                - gaps_between(children.len(), node.style.gap);
            self.is_too_small_for_the_terminals((placed.node, extent), (axis, cell))
        });
        let (padding, gap) = if is_too_small {
            (0.0, 0.0)
        } else {
            (node.style.padding, node.style.gap)
        };
        let room = Room {
            area: inside(placed.area, padding),
            fits,
        };
        let along = axis.extent_of(room.area);
        let sizes: Vec<(f32, f32)> = children
            .iter()
            .map(|child| self.base_and_share(*child, (axis, room)))
            .collect();
        let bases: f32 = sizes.iter().map(|(base, _)| base).sum();
        let shares: f32 = sizes.iter().map(|(_, share)| share).sum();
        let left_over = (along - bases - gaps_between(children.len(), gap)).max(0.0);
        let added = |share: f32| {
            if shares > 0.0 {
                left_over * share / shares
            } else {
                0.0
            }
        };
        let mut children = SizedChildren {
            sizes: children
                .into_iter()
                .zip(sizes)
                .map(|(child, (base, share))| (child, base + added(share)))
                .collect(),
            gap,
        };
        if let Some(cell) = cell {
            self.keep_the_terminals(&mut children, (axis, along, cell));
        }
        let mut start = axis.start_of(room.area);
        let mut areas = Vec::new();
        for (child, size) in children.sizes {
            let beside =
                self.across_the_direction((child, node.style.align), (axis.turned(), room));
            areas.push((child, axis.area((start, size), beside)));
            start += size + gap;
        }
        areas
    }

    #[must_use]
    pub fn layout(&self, scrolls: &Scrolls) -> Layout {
        self.layout_with_the_cells(scrolls, None)
    }

    #[must_use]
    pub fn layout_with_the_cells(&self, scrolls: &Scrolls, cell: Option<Size>) -> Layout {
        let mut layout = Layout::default();
        let window = root_of(PartName::Window, Area::at_the_origin(self.size));
        self.lay_out_from((&mut layout, window), (scrolls, cell));
        layout
    }

    pub fn lay_out_over_the_window(
        &self,
        (layout, part): (&mut Layout, PartName),
        (scrolls, area): (&Scrolls, Area),
    ) {
        if self.tree(part).is_some() {
            self.lay_out_from((layout, root_of(part, area)), (scrolls, None));
        }
    }

    #[must_use]
    pub fn width_wanted_by(&self, part: PartName) -> Option<f32> {
        self.wanted(root_in(part), Axis::Across)
    }

    #[must_use]
    pub fn height_wanted_by(&self, part: PartName) -> Option<f32> {
        self.wanted(root_in(part), Axis::Down)
    }

    fn lay_out_from(
        &self,
        (layout, root): (&mut Layout, Placed),
        (scrolls, cell): (&Scrolls, Option<Size>),
    ) {
        let mut left = vec![(root, FitsItsChildren::default())];
        while let Some((placed, fits)) = left.pop() {
            layout.placed.push(placed);
            let mut children = self.areas_of_the_children((&placed, fits), cell);
            let is_a_scroll = self
                .node(placed.node)
                .is_some_and(|node| node.kind == NodeKind::Scroll);
            if is_a_scroll {
                let scrolled = self.scrolled(&placed, (&children, layout, scrolls));
                for (_, area) in &mut children {
                    area.y -= scrolled.offset;
                }
                layout.scrolled.push(scrolled);
            }
            left.extend(children.into_iter().rev().map(|(node, area)| {
                let is_so_in = |axis| self.fits_its_children((node, axis), (placed.node, fits));
                let fits = FitsItsChildren {
                    across: is_so_in(Axis::Across),
                    down: is_so_in(Axis::Down),
                };
                let seen = placed.seen.and_then(|around| common(around, area));
                (Placed { node, area, seen }, fits)
            }));
        }
    }

    fn scrolled(
        &self,
        placed: &Placed,
        (children, layout, scrolls): (&[(NodePlace, Area)], &Layout, &Scrolls),
    ) -> Scrolled {
        let part = placed.node.part;
        let before = layout.scrolled.iter();
        let place = ScrollPlace {
            part,
            scrolls_before_it: before.filter(|other| other.place.part == part).count(),
        };
        let padding = self
            .node(placed.node)
            .map_or(0.0, |node| node.style.padding);
        let end = children
            .last()
            .map_or(placed.area.y, |(_, area)| area.y + area.height + padding);
        let most = (end - placed.area.y - placed.area.height).max(0.0);
        Scrolled {
            node: placed.node,
            area: placed.area,
            place,
            seen: placed.seen,
            offset: scrolls.offset_at(place).min(most),
            most,
        }
    }

    #[must_use]
    pub fn place_of(&self, layout: &Layout, name: PlaceName) -> Option<Area> {
        layout
            .placed
            .iter()
            .find(|placed| {
                self.node(placed.node)
                    .is_some_and(|node| node.place() == Some(name))
            })
            .map(|placed| placed.area)
    }

    #[must_use]
    pub fn text_with_the_name_of(&self, layout: &Layout, tab: TabNumber) -> Option<Placed> {
        let shows_it = |placed: &&Placed| {
            self.node(placed.node)
                .is_some_and(|node| node.name_of() == Some(tab))
        };
        let mut texts = layout.placed.iter().filter(shows_it);
        texts
            .clone()
            .find(|placed| placed.node.part == PartName::AgentList)
            .or_else(|| texts.next())
            .copied()
    }

    #[must_use]
    pub fn find_field(&self, layout: &Layout) -> Option<Placed> {
        let is_the_field = |placed: &&Placed| {
            PARTS_WITH_A_FIELD.contains(&placed.node.part)
                && self.node(placed.node).is_some_and(Node::is_the_find_field)
        };
        layout.placed.iter().find(is_the_field).copied()
    }

    #[must_use]
    pub fn row_of(&self, layout: &Layout, tab: TabNumber) -> Option<Placed> {
        let text = self.text_with_the_name_of(layout, tab)?;
        let middle = |area: Area| Point {
            x: area.x + area.width / 2.0,
            y: area.y + area.height / 2.0,
        };
        let names_of_others: Vec<Point> = layout
            .placed
            .iter()
            .filter(|placed| {
                self.node(placed.node)
                    .and_then(Node::name_of)
                    .is_some_and(|other| other != tab)
            })
            .map(|placed| middle(placed.area))
            .collect();
        let is_its_row = |placed: &&Placed| {
            placed.node.part == text.node.part
                && placed.area.holds(middle(text.area))
                && !names_of_others
                    .iter()
                    .any(|other| placed.area.holds(*other))
                && self
                    .node(placed.node)
                    .is_some_and(|node| node.kind != NodeKind::Scroll)
        };
        layout.placed.iter().find(is_its_row).copied()
    }
}
