use std::mem;

use hanji_configuration::layout::{Layout, LinesOfOnePoint, NodePlace, Placed, Plan, Scrolls};
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::picture::{Field, TextLook};
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::tree::{NodeKind, PlaceName, Trees};
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::numbers::{Room, TabNumber, TerminalNumber};

use crate::rooms::{RoomOfATerminal, room_told};
use crate::session::Session;
use crate::session::command_palette::OpenPalette;
use crate::session::finding::FindBar;

pub(super) const EACH_TERMINAL_OF_A_TAB: [TerminalOfATab; 2] =
    [TerminalOfATab::Agent, TerminalOfATab::Drawer];

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct LaidOut {
    pub(super) plan: Option<Plan>,
    pub(super) layout: Layout,
    cell: Option<Size>,
    over_the_window: Vec<(PartName, Area)>,
    scrolls: Scrolls,
    follows: Option<TabNumber>,
    follows_the_field: bool,
    has_scrolled: bool,
    pub(super) waits_for_the_trees: bool,
}

fn place_name_of(which: TerminalOfATab) -> PlaceName {
    match which {
        TerminalOfATab::Agent => PlaceName::AgentTerminal,
        TerminalOfATab::Drawer => PlaceName::Drawer,
    }
}

fn around(one: Area, other: Area) -> Area {
    let x = one.x.min(other.x);
    let y = one.y.min(other.y);
    Area {
        x,
        y,
        width: (one.x + one.width).max(other.x + other.width) - x,
        height: (one.y + one.height).max(other.y + other.height) - y,
    }
}

fn without_the_find_bar(place: Area, bar: Area) -> Area {
    let end_of = |area: Area| area.y + area.height;
    if bar.y <= place.y {
        Area {
            y: end_of(bar),
            height: end_of(place) - end_of(bar),
            ..place
        }
    } else if end_of(bar) >= end_of(place) {
        Area {
            height: bar.y - place.y,
            ..place
        }
    } else {
        place
    }
}

impl LaidOut {
    pub(super) fn follow(&mut self, tab: TabNumber) {
        self.follows = Some(tab);
    }

    pub(super) fn show_the_field(&mut self) {
        self.follows_the_field = true;
    }

    pub(super) fn turn(&mut self, point: Point, down: f32) {
        if self.scrolls.turn(&self.layout, (point, down)) {
            self.follows = None;
            self.has_scrolled = true;
        }
    }

    pub(super) fn turn_the_part(&mut self, part: PartName, (point, down): (Point, f32)) {
        self.has_scrolled |= self
            .scrolls
            .turn_in_the_part(&self.layout, (part, point, down));
    }

    pub(super) fn go_to_the_start_of(&mut self, part: PartName) {
        self.scrolls.go_to_the_start_of(part);
        self.has_scrolled = true;
    }

    pub(super) fn area_of(&self, which: TerminalOfATab) -> Option<Area> {
        self.plan
            .as_ref()?
            .place_of(&self.layout, place_name_of(which))
    }

    fn take(&mut self, plan: Plan, cell: Option<Size>) {
        let is_as_before = self.plan.as_ref() == Some(&plan) && self.cell == cell;
        if is_as_before && !self.has_scrolled {
            return;
        }
        self.plan = Some(plan);
        self.cell = cell;
        self.has_scrolled = false;
        self.lay_out_the_window();
    }

    fn lay_out_the_window(&mut self) {
        if let Some(plan) = &self.plan {
            self.layout = plan.layout_with_the_cells(&self.scrolls, self.cell);
            self.over_the_window.clear();
        }
    }

    fn scroll_to(&mut self, find: impl Fn(&Plan, &Layout) -> Option<Placed>) -> bool {
        let Some(plan) = &self.plan else {
            return false;
        };
        let Some(placed) = find(plan, &self.layout) else {
            return false;
        };
        if self.scrolls.show(&self.layout, &placed) {
            self.lay_out_the_window();
        }
        true
    }

    fn scroll_to_what_it_follows(&mut self, tab_of_the_field: Option<TabNumber>) {
        if let Some(tab) = self.follows
            && self.scroll_to(|plan, layout| plan.row_of(layout, tab))
        {
            self.follows = None;
        }
        match tab_of_the_field.filter(|_| self.follows_the_field) {
            Some(tab) => {
                let is_found =
                    self.scroll_to(|plan, layout| plan.text_with_the_name_of(layout, tab));
                self.follows_the_field = !is_found;
            }
            None => self.follows_the_field = false,
        }
    }

    fn put_over_the_window(&mut self, wanted: Vec<(PartName, Area)>) {
        if self.over_the_window == wanted {
            return;
        }
        if !self.over_the_window.is_empty() {
            self.lay_out_the_window();
        }
        if let Some(plan) = &self.plan {
            for (part, area) in &wanted {
                if *part == PartName::FirstStart {
                    self.layout.hide_every_node();
                }
                plan.lay_out_over_the_window((&mut self.layout, *part), (&self.scrolls, *area));
            }
        }
        self.over_the_window = wanted;
    }

    fn lay_out_anew(&mut self) {
        let over_the_window = mem::take(&mut self.over_the_window);
        self.lay_out_the_window();
        self.put_over_the_window(over_the_window);
    }

    pub(super) fn scroll_over_the_window_to(&mut self, placed: &Placed) {
        let is_scrolled = self
            .plan
            .as_ref()
            .is_some_and(|plan| plan.scroll_to_the_line((&self.layout, &mut self.scrolls), placed));
        if is_scrolled {
            self.lay_out_anew();
        }
    }

    pub(super) fn show_over_the_window(&mut self, placed: &Placed) {
        if self.scrolls.show(&self.layout, placed) {
            self.lay_out_anew();
        }
    }

    pub(super) fn find_field(&self) -> Option<Placed> {
        self.plan.as_ref()?.find_field(&self.layout)
    }

    pub(super) fn text_of_the_field(&self, tab: TabNumber) -> Option<Placed> {
        self.plan.as_ref()?.text_with_the_name_of(&self.layout, tab)
    }
}

impl Session {
    fn plan(&self, is_the_drawer_open: bool) -> Option<Plan> {
        let window = self.app.window()?;
        let trees = self.configuration.runtime.trees();
        Some(Plan {
            trees: if self.is_the_quick_terminal() {
                Trees {
                    find_bar: trees.find_bar.clone(),
                    ..Trees::default()
                }
            } else {
                trees.clone()
            },
            size: window.size,
            is_the_drawer_open,
            lines: LinesOfOnePoint {
                of_macos: self.app.fonts.height_of_a_line_of_macos(1.0)?,
                of_the_terminal: self.app.fonts.height_of_a_line_of_the_terminal(1.0)?,
            },
        })
    }

    pub(super) fn cell(&self) -> Option<Size> {
        Some(self.app.grid()?.cell)
    }

    pub(super) fn is_the_drawer_open(&self) -> bool {
        self.shown
            .and_then(|tab| self.computer.tab(tab))
            .is_some_and(|tab| tab.drawer_is_open)
    }

    pub(super) fn lay_out(&mut self) {
        let Some(plan) = self.plan(self.is_the_drawer_open()) else {
            return;
        };
        self.laid_out.take(plan, self.cell());
        let tab_of_the_field = self.field.as_ref().map(|field| field.tab);
        self.laid_out.scroll_to_what_it_follows(tab_of_the_field);
        self.show_the_current_match();
        let mut areas = EACH_TERMINAL_OF_A_TAB
            .into_iter()
            .filter_map(|which| self.laid_out.area_of(which));
        self.app.place_of_the_terminals = areas
            .next()
            .map(|first| areas.fold(first, around))
            .filter(|_| self.has_a_configuration);
        let find_bar = self.area_of_the_find_bar();
        self.app.place_of_the_notices = self
            .app
            .place_of_the_terminals
            .map(|place| find_bar.map_or(place, |bar| without_the_find_bar(place, bar)));
        if self.area_of_the_first_start().is_some() {
            self.app.place_of_the_notices = None;
        }
        self.laid_out
            .put_over_the_window(self.parts_over_the_window());
        self.show_the_row_of_the_chosen_command();
    }

    fn parts_over_the_window(&self) -> Vec<(PartName, Area)> {
        let named = |part: PartName| move |area: Area| (part, area);
        let first_start = self
            .area_of_the_first_start()
            .map(named(PartName::FirstStart));
        let find_bar = self.area_of_the_find_bar().map(named(PartName::FindBar));
        let settings = self.area_of_the_settings().map(named(PartName::Settings));
        let command_palette = self
            .area_of_the_command_palette()
            .map(named(PartName::CommandPalette));
        first_start
            .or(find_bar)
            .or(settings)
            .into_iter()
            .chain(command_palette)
            .collect()
    }

    pub(super) fn keep_the_field(&mut self) {
        let Some(tab) = self.field.as_ref().map(|field| field.tab) else {
            return;
        };
        let runtime = &self.configuration.runtime;
        let is_being_built = runtime.draws() || runtime.wants_a_frame();
        if !is_being_built && self.laid_out.text_of_the_field(tab).is_none() {
            self.close_the_field();
        }
    }

    pub(super) fn field_in_its_place(&self) -> Option<(NodePlace, Field)> {
        let (placed, parts) = if let Some(field) = &self.field {
            (self.laid_out.text_of_the_field(field.tab)?, field.parts())
        } else {
            let of_the_palette = self.command_palette.as_ref().map(OpenPalette::parts);
            let parts = of_the_palette.or_else(|| self.find_bar.as_ref().map(FindBar::parts))?;
            (self.laid_out.find_field()?, parts)
        };
        let node = self.laid_out.plan.as_ref()?.node(placed.node)?;
        let NodeKind::Text(text) = &node.kind else {
            return None;
        };
        let colors = self.app.colors()?;
        let field = Field {
            area: placed.area,
            look: TextLook {
                is_in_the_font_of_the_terminal: text.is_in_the_font_of_the_terminal,
                is_bold: text.is_bold,
                size: text.size,
            },
            color: text.color.unwrap_or(colors.text.opaque()),
            color_of_the_cursor: colors.cursor.opaque(),
            color_of_the_selection: colors.selection.opaque(),
            has_the_cursor_before_the_selection: parts.has_the_cursor_before_the_selection,
            before: parts.before,
            selected: parts.selected,
            composition: parts.composition,
            after: parts.after,
        };
        Some((placed.node, field))
    }

    pub(super) fn room_for(&self, which: TerminalOfATab, with_the_drawer: bool) -> Option<Room> {
        let grid = self.app.grid()?;
        let plan = self.plan(with_the_drawer)?;
        let layout = plan.layout_with_the_cells(&Scrolls::default(), Some(grid.cell));
        room_told(grid.room_in(plan.place_of(&layout, place_name_of(which))?))
    }

    pub(super) fn terminals_in_the_window(&self) -> Vec<(TerminalOfATab, TerminalNumber, Area)> {
        if let Some(terminal) = self.quick_terminal() {
            let which = TerminalOfATab::Agent;
            let area = self.laid_out.area_of(which);
            return area
                .map(|area| (which, terminal, area))
                .into_iter()
                .collect();
        }
        let Some(tab) = self.shown else {
            return Vec::new();
        };
        EACH_TERMINAL_OF_A_TAB
            .into_iter()
            .filter_map(|which| {
                let terminal = self.computer.terminal_of(tab, which)?;
                Some((which, terminal, self.laid_out.area_of(which)?))
            })
            .collect()
    }

    pub(super) fn rooms_in_the_window(&self) -> Option<Vec<RoomOfATerminal>> {
        let grid = self.app.grid()?;
        let rooms = self
            .terminals_in_the_window()
            .into_iter()
            .filter_map(|(_, terminal, area)| Some((terminal, room_told(grid.room_in(area))?)));
        Some(rooms.collect())
    }
}
