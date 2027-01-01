mod dragging;
pub(super) mod reaching;
mod waiting;

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use hanji_configuration::clicks::Clicks;
use hanji_configuration::definitions::Order as Command;
use hanji_configuration::dragging::Grabbed;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::order::{Act, Order, ShapeOfTheMouse};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::{
    Button, Modifier, Modifiers, Mouse, MousePhase, Wheel, WheelUnit,
};
use hanji_configuration::tree::Node;
use hanji_configuration::view::TerminalOfATab;
use hanji_configuration::whole_numbers::whole_part_of;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::screen::{Mode, MouseReports};
use hanji_protocol::viewer::{FromViewer, InputSource, ReadHistory};

use crate::accessibility::ActOfAPress;
use crate::addresses::{Opening, opening_of, opening_of_what_another_computer_shows};
use crate::app::ReachedInTheApp;
use crate::contents::beyond::Run;
use crate::contents::copying::{CopyStep, Copying, Failure};
use crate::contents::text::{Link, Position};
use crate::contents::{Contents, Taken, WantedRows};
use crate::drawing::address::PointedAddress;
use crate::keys::bytes_of_a_cursor_key;
use crate::menus::MenuItem;
use crate::mouse::{Happened, MouseEvent};
use crate::name_field::NameField;
use crate::selecting::Selecting;
use crate::session::Session;
use crate::session::asking::NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB;
use crate::session::command_palette::OpenPalette;
use crate::session::finding::FindBar;
use crate::session::pointing::dragging::ListInMotion;
use crate::session::pointing::reaching::{
    DoesInATerminal, PlaceInThePalette, Reached, ReachedTerminal, ShapeOfAPress,
};
use crate::session::pointing::waiting::WaitForRows;

const TIME_BETWEEN_TWO_ROWS_OF_A_HELD_DRAG: Duration = Duration::from_millis(50);
const OPENS_THE_FILE_OF_THE_CONFIGURATION: &str = "open-settings-file";
const ASKS_AN_AGENT_FOR_THE_SETTINGS: &str = "open-settings-agent";
const OPENS_THE_COMMAND_PALETTE: &str = "open-command-palette";
const UP: char = 'A';
const DOWN: char = 'B';

#[derive(Clone, PartialEq, Eq, Debug)]
enum HeldBy {
    App,
    TryAgain,
    Button(u32),
    Panel(u32),
    Program(TerminalNumber),
    Selecting(Selecting),
    Link(TerminalNumber, Link),
    Node(Option<Grabbed>),
    Tab(Grabbed),
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Turned {
    terminal: TerminalNumber,
    points: f32,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Pointing {
    pub(super) point: Option<Point>,
    modifiers: Modifiers,
    held: Vec<(Button, HeldBy)>,
    waiting: VecDeque<Mouse>,
    wait_for_rows: Option<WaitForRows>,
    clicks: Clicks,
    turned: Option<Turned>,
    last_report: Option<(TerminalNumber, CellPlace)>,
    drag_goes_on_at: Option<Instant>,
    list_in_motion: Option<ListInMotion>,
    link: Option<(TerminalNumber, Link)>,
    terminal_for_a_menu: Option<TerminalNumber>,
    closed_the_palette: bool,
    shape_of_a_press: Option<ShapeOfAPress>,
    shown_shape: ShapeOfTheMouse,
}

impl Pointing {
    pub(super) fn let_the_app_have(&mut self, mouse: Mouse, reached: ReachedInTheApp) {
        self.drop_what_waits();
        self.follow(mouse);
        let held = match reached {
            ReachedInTheApp::TryAgain => HeldBy::TryAgain,
            ReachedInTheApp::Notice | ReachedInTheApp::WhyItHasNoHolder => HeldBy::App,
        };
        self.hold(mouse.button, held);
    }

    pub(super) fn forget_the_terminals(&mut self) {
        self.drop_what_waits();
        for (_, held) in &mut self.held {
            *held = HeldBy::App;
        }
        self.turned = None;
        self.last_report = None;
        self.drag_goes_on_at = None;
        self.list_in_motion = None;
    }

    pub(super) fn lose_the_releases(&mut self) {
        self.held
            .retain(|(_, held)| matches!(held, HeldBy::Program(_)));
        self.drag_goes_on_at = None;
        self.list_in_motion = None;
    }

    pub(super) fn lose_the_releases_to_what_opens(&mut self) {
        self.lose_the_releases();
        self.shape_of_a_press = None;
    }

    pub(super) fn forget_the_pointer(&mut self) {
        self.point = None;
    }

    pub(super) fn hold_the_modifiers(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
    }

    pub(super) fn next_change(&self) -> Option<Instant> {
        let end_of_the_wait = self.wait_for_rows.map(|wait| wait.ends_at);
        let next_row_of_the_list = self.list_in_motion.map(|moving| moving.goes_on_at);
        self.drag_goes_on_at
            .into_iter()
            .chain(end_of_the_wait)
            .chain(next_row_of_the_list)
            .min()
    }

    pub(super) fn link_in(&self, terminal: TerminalNumber) -> Option<&Link> {
        self.link
            .as_ref()
            .filter(|(held, _)| *held == terminal)
            .map(|(_, link)| link)
    }

    fn follow(&mut self, mouse: Mouse) {
        self.point = Some(mouse.point);
        self.modifiers = mouse.modifiers;
    }

    fn hold(&mut self, button: Button, held: HeldBy) {
        self.held.retain(|(other, _)| *other != button);
        self.held.push((button, held));
    }

    fn let_go(&mut self, button: Button) -> Option<HeldBy> {
        let place = self.held.iter().position(|(other, _)| *other == button)?;
        Some(self.held.remove(place).1)
    }

    pub(super) fn holds_a_button(&self) -> bool {
        !self.held.is_empty()
    }

    fn held_by(&self, button: Button) -> Option<&HeldBy> {
        self.held
            .iter()
            .find(|(other, _)| *other == button)
            .map(|(_, held)| held)
    }

    pub(super) fn held_selecting_in(
        &self,
        terminal: TerminalNumber,
    ) -> Option<(Button, Selecting)> {
        self.held.iter().find_map(|(button, held)| match held {
            HeldBy::Selecting(selecting) if selecting.terminal == terminal => {
                Some((*button, *selecting))
            }
            HeldBy::App
            | HeldBy::TryAgain
            | HeldBy::Button(_)
            | HeldBy::Panel(_)
            | HeldBy::Program(_)
            | HeldBy::Selecting(_)
            | HeldBy::Link(..)
            | HeldBy::Node(_)
            | HeldBy::Tab(_) => None,
        })
    }

    fn rows_turned(&mut self, terminal: TerminalNumber, (down, row): (f32, f32)) -> i64 {
        let before = self
            .turned
            .filter(|turned| turned.terminal == terminal)
            .map_or(0.0, |turned| turned.points);
        let points = before + down;
        let rows = whole_part_of(points.abs() / row);
        let left = points.abs() - f32::from(rows) * row;
        self.turned = Some(Turned {
            terminal,
            points: left.copysign(points),
        });
        if points < 0.0 {
            -i64::from(rows)
        } else {
            i64::from(rows)
        }
    }
}

fn way_beyond(area: Area, point: Point) -> i64 {
    if point.y < area.y {
        -1
    } else {
        i64::from(point.y >= area.y + area.height)
    }
}

impl Session {
    fn terminal_under(&self, point: Point) -> Option<(TerminalOfATab, TerminalNumber)> {
        let find_bar = self.laid_out.layout.area_of_the_part(PartName::FindBar);
        let is_covered = self.are_the_settings_open || self.the_first_start_stands();
        if is_covered || find_bar.is_some_and(|area| area.holds(point)) {
            return None;
        }
        self.terminals_in_the_window()
            .into_iter()
            .find(|(_, _, area)| area.holds(point))
            .map(|(which, terminal, _)| (which, terminal))
    }

    pub(super) fn area_of_the_terminal(&self, terminal: TerminalNumber) -> Option<Area> {
        self.terminals_in_the_window()
            .into_iter()
            .find(|(_, held, _)| *held == terminal)
            .map(|(_, _, area)| area)
    }

    fn contents_of(&self, terminal: TerminalNumber) -> Option<&Contents> {
        Some(&self.computer.terminal(terminal)?.contents)
    }

    fn cell_nearest_to(&self, point: Point, terminal: TerminalNumber) -> Option<CellPlace> {
        let situation = self.app.situation(self.now)?;
        let shown = self.shown_terminal(terminal)?;
        Some(shown.nearest_cell_to(point, &situation))
    }

    fn position_nearest_to(&self, point: Point, terminal: TerminalNumber) -> Option<Position> {
        let place = self.cell_nearest_to(point, terminal)?;
        Some(self.contents_of(terminal)?.position_of(place))
    }

    fn has_the_mouse(&self, terminal: TerminalNumber, modifiers: Modifiers) -> bool {
        !modifiers.hold(Modifier::Shift)
            && self.contents_of(terminal).is_some_and(|contents| {
                contents.modes().mouse != MouseReports::None && !contents.is_in_the_history()
            })
    }

    fn report(&mut self, terminal: TerminalNumber, event: MouseEvent) {
        let modes = self.forms_of(terminal).modes;
        let Some(bytes) = event.bytes(modes) else {
            return;
        };
        let source = match event.happened {
            Happened::Button(MousePhase::Press | MousePhase::PressThatActivates, _)
            | Happened::WheelUp
            | Happened::WheelDown => InputSource::Typed,
            Happened::Button(MousePhase::Drag | MousePhase::Release | MousePhase::Motion, _) => {
                InputSource::Report
            }
        };
        self.send_input(terminal, (source, bytes));
    }

    fn report_the_button(&mut self, terminal: TerminalNumber, mouse: Mouse) {
        let Some(place) = self.cell_nearest_to(mouse.point, terminal) else {
            return;
        };
        let is_a_move = match mouse.phase {
            MousePhase::Drag | MousePhase::Motion => true,
            MousePhase::Press | MousePhase::Release | MousePhase::PressThatActivates => false,
        };
        let is_where_it_was = self.pointing.last_report == Some((terminal, place));
        self.pointing.last_report = Some((terminal, place));
        if is_a_move && is_where_it_was {
            return;
        }
        let button = if mouse.phase == MousePhase::Motion {
            Button::Left
        } else {
            mouse.button
        };
        let event = MouseEvent {
            happened: Happened::Button(mouse.phase, button),
            modifiers: mouse.modifiers,
            place,
        };
        self.report(terminal, event);
    }

    fn act_on_the_mouse(&mut self, mouse: Mouse) {
        self.pointing.follow(mouse);
        match mouse.phase {
            MousePhase::Press => {
                if self.app.takes_input() {
                    let held = self.press_the_mouse(mouse);
                    self.pointing.hold(mouse.button, held);
                    if let Some(terminal) = self.pointing.terminal_for_a_menu.take() {
                        self.open_a_menu_for_the_text_of(terminal);
                    }
                }
            }
            MousePhase::Drag => self.drag(mouse),
            MousePhase::Release => {
                if let Some(held) = self.pointing.let_go(mouse.button) {
                    self.let_go_of(held, mouse);
                }
            }
            MousePhase::Motion => self.move_the_pointer(mouse),
            MousePhase::PressThatActivates => {}
        }
    }

    fn move_the_pointer(&mut self, mouse: Mouse) {
        if !self.app.takes_input() {
            return;
        }
        let reached = self.reached_below_the_app_at((mouse.point, mouse.modifiers));
        if reached.lies_over_the_window() {
            return;
        }
        match reached.terminal() {
            Some(under) if self.has_the_mouse(under.terminal, mouse.modifiers) => {
                self.report_the_button(under.terminal, mouse);
            }
            Some(_) | None => self.pointing.last_report = None,
        }
    }

    fn press_the_mouse(&mut self, mouse: Mouse) -> HeldBy {
        if self.pointing.goes_on_with_what_closed_the_palette(mouse) {
            return HeldBy::App;
        }
        self.pointing.closed_the_palette = false;
        let is_left = mouse.button == Button::Left;
        match self.reached_below_the_app_at((mouse.point, mouse.modifiers)) {
            Reached::Question(Some(number)) if is_left => HeldBy::Button(number),
            Reached::Panel(Some(number)) if is_left => HeldBy::Panel(number),
            Reached::InTheApp(_)
            | Reached::Question(_)
            | Reached::Panel(_)
            | Reached::FieldOfThePanel
            | Reached::InThePalette(PlaceInThePalette::Field | PlaceInThePalette::Nothing)
            | Reached::NameField => HeldBy::App,
            Reached::InThePalette(PlaceInThePalette::Command) => {
                self.click_the_nodes(mouse);
                self.click_the_nodes_secondarily(mouse);
                HeldBy::Node(None)
            }
            Reached::BesideThePalette => {
                self.close_the_command_palette();
                self.pointing.closed_the_palette = true;
                HeldBy::App
            }
            Reached::ButtonOfAText(number) if is_left => {
                self.close_the_field();
                HeldBy::Button(number)
            }
            Reached::Terminal(under) => {
                self.close_the_field();
                self.press_in_a_terminal(mouse, under)
            }
            Reached::ButtonOfAText(_) | Reached::Node | Reached::FindField | Reached::Nothing => {
                self.close_the_field();
                self.click_the_nodes(mouse);
                self.click_the_nodes_secondarily(mouse);
                HeldBy::Node(self.grabbed_by(mouse))
            }
        }
    }

    fn click_the_nodes(&mut self, mouse: Mouse) {
        let (Some(plan), Some(window)) = (&self.laid_out.plan, self.app.window()) else {
            return;
        };
        let longest = window.milliseconds_of_a_double_click;
        let shown = (plan, &self.laid_out.layout);
        if let Some(order) = self.pointing.clicks.take((mouse, longest), shown) {
            self.run_what_was_clicked(order);
        }
    }

    fn run_what_was_clicked(&mut self, order: Command) {
        let is_of_the_palette = self.command_palette.is_some();
        if is_of_the_palette {
            self.close_the_command_palette();
            self.pointing.closed_the_palette = true;
        }
        if !(is_of_the_palette && self.closes_the_settings_by(&order)) {
            self.configuration.runtime.run_a_click(order);
        }
    }

    fn click_the_nodes_secondarily(&mut self, mouse: Mouse) {
        let Some(plan) = &self.laid_out.plan else {
            return;
        };
        let takes_it = |node: &Node| node.on_secondary_click.is_some();
        let order = plan
            .innermost_at((&self.laid_out.layout, mouse.point), takes_it)
            .filter(|_| mouse.asks_for_a_menu())
            .filter(|placed| {
                self.command_palette.is_none() || placed.node.part == PartName::CommandPalette
            })
            .and_then(|placed| plan.node(placed.node)?.on_secondary_click.clone());
        if let Some(order) = order {
            self.run_what_was_clicked(order);
        }
    }

    fn link_under(&self, point: Point, terminal: TerminalNumber) -> Option<Link> {
        let position = self.position_nearest_to(point, terminal)?;
        self.contents_of(terminal)?.link_at(position)
    }

    fn press_in_a_terminal(&mut self, mouse: Mouse, under: ReachedTerminal) -> HeldBy {
        let ReachedTerminal {
            which,
            terminal,
            does,
        } = under;
        self.close_the_find_bar();
        let moves_the_focus = which != self.focus();
        self.give_the_keys_to(which);
        if mouse.button == Button::Left
            && let DoesInATerminal::OpensALink(link) = does
        {
            return HeldBy::Link(terminal, link);
        }
        let is_under_a_text = does == DoesInATerminal::GivesItTheKeys;
        if !is_under_a_text && self.has_the_mouse(terminal, mouse.modifiers) {
            if moves_the_focus {
                return HeldBy::App;
            }
            self.report_the_button(terminal, mouse);
            return HeldBy::Program(terminal);
        }
        if mouse.button == Button::Right {
            self.pointing.terminal_for_a_menu = Some(terminal);
        }
        if mouse.button != Button::Left || is_under_a_text {
            return HeldBy::App;
        }
        self.begin_to_select(mouse, terminal)
            .map_or(HeldBy::App, HeldBy::Selecting)
    }

    fn begin_to_select(&mut self, mouse: Mouse, terminal: TerminalNumber) -> Option<Selecting> {
        let position = self.position_nearest_to(mouse.point, terminal)?;
        let mut selecting = if mouse.modifiers.hold(Modifier::Shift) && mouse.clicks < 2 {
            let before = self
                .selection
                .filter(|selected| selected.terminal == terminal);
            match before {
                Some(selected) => Selecting::further(selected, position),
                None => self.new_selecting(mouse, (terminal, position))?,
            }
        } else {
            self.selection = None;
            self.new_selecting(mouse, (terminal, position))?
        };
        self.select_to(&mut selecting, position);
        Some(selecting)
    }

    fn new_selecting(
        &self,
        mouse: Mouse,
        (terminal, position): (TerminalNumber, Position),
    ) -> Option<Selecting> {
        let contents = self.contents_of(terminal)?;
        Selecting::at(position, mouse.clicks, (terminal, contents))
    }

    fn select_to(&mut self, selecting: &mut Selecting, position: Position) {
        let selected = self
            .computer
            .terminal(selecting.terminal)
            .and_then(|known| selecting.to(position, &known.contents));
        if selected.is_some() {
            self.selection = selected;
        }
    }

    fn drag(&mut self, mouse: Mouse) {
        match self.pointing.held_by(mouse.button).cloned() {
            Some(HeldBy::Program(terminal)) => self.report_the_button(terminal, mouse),
            Some(HeldBy::Selecting(selecting)) => self.drag_the_selection(selecting, mouse),
            Some(HeldBy::Node(Some(grabbed))) => self.begin_to_drag_a_tab(grabbed, mouse),
            Some(
                HeldBy::App
                | HeldBy::TryAgain
                | HeldBy::Button(_)
                | HeldBy::Panel(_)
                | HeldBy::Link(..)
                | HeldBy::Node(None)
                | HeldBy::Tab(_),
            )
            | None => {}
        }
    }

    fn drag_the_selection(&mut self, mut selecting: Selecting, mouse: Mouse) {
        let terminal = selecting.terminal;
        let Some(position) = self.position_nearest_to(mouse.point, terminal) else {
            return;
        };
        self.select_to(&mut selecting, position);
        self.pointing
            .hold(mouse.button, HeldBy::Selecting(selecting));
        let is_beyond_an_edge = self
            .area_of_the_terminal(terminal)
            .is_some_and(|area| way_beyond(area, mouse.point) != 0);
        self.pointing.drag_goes_on_at = is_beyond_an_edge.then(|| {
            self.pointing
                .drag_goes_on_at
                .unwrap_or(self.now + TIME_BETWEEN_TWO_ROWS_OF_A_HELD_DRAG)
        });
    }

    pub(super) fn go_on_with_a_held_drag(&mut self, terminal: TerminalNumber, taken: &Taken) {
        let Some((button, selecting)) = self.pointing.held_selecting_in(terminal) else {
            return;
        };
        let Some(contents) = self.contents_of(terminal) else {
            return;
        };
        let mut selecting = selecting.over_the_text_of(taken, contents);
        let position = self
            .pointing
            .point
            .filter(|_| self.selection.is_some())
            .and_then(|point| self.position_nearest_to(point, terminal));
        if let Some(position) = position {
            self.select_to(&mut selecting, position);
        }
        self.pointing.hold(button, HeldBy::Selecting(selecting));
    }

    pub(super) fn advance_a_held_drag(&mut self) {
        if self
            .pointing
            .drag_goes_on_at
            .is_none_or(|time| self.now < time)
        {
            return;
        }
        self.pointing.drag_goes_on_at = None;
        let (Some(point), Some(HeldBy::Selecting(mut selecting))) = (
            self.pointing.point,
            self.pointing.held_by(Button::Left).cloned(),
        ) else {
            return;
        };
        let terminal = selecting.terminal;
        let Some(area) = self.area_of_the_terminal(terminal) else {
            return;
        };
        let way = way_beyond(area, point);
        if way == 0 {
            return;
        }
        self.pointing.drag_goes_on_at = Some(self.now + TIME_BETWEEN_TWO_ROWS_OF_A_HELD_DRAG);
        if let Some(known) = self.computer.terminal_mut(terminal) {
            known.contents.scroll_by(way);
        }
        if let Some(position) = self.position_nearest_to(point, terminal) {
            self.select_to(&mut selecting, position);
            self.pointing
                .hold(Button::Left, HeldBy::Selecting(selecting));
        }
    }

    fn let_go_of(&mut self, held: HeldBy, mouse: Mouse) {
        match held {
            HeldBy::App | HeldBy::TryAgain => {}
            HeldBy::Button(number) => {
                let reached = self.reached_below_the_app_at((mouse.point, mouse.modifiers));
                if reached.number() == Some(number) {
                    self.press_the_button(number);
                }
            }
            HeldBy::Panel(number) => {
                let panel = self.placed_panel();
                if panel.and_then(|panel| panel.number_at(mouse.point)) == Some(number) {
                    self.press_in_the_panel(number);
                }
            }
            HeldBy::Program(terminal) => self.report_the_button(terminal, mouse),
            HeldBy::Selecting(selecting) => {
                self.drag_the_selection(selecting, mouse);
                self.pointing.let_go(mouse.button);
                self.pointing.drag_goes_on_at = None;
                let options = &self.configuration.runtime.layers().options;
                if self.selection.is_some() && options.copies_on_select != Some(false) {
                    self.copy_the_selection();
                }
            }
            HeldBy::Link(terminal, link) => {
                let is_over_the_terminal = self
                    .area_of_the_terminal(terminal)
                    .is_some_and(|area| area.holds(mouse.point));
                if is_over_the_terminal
                    && self.link_under(mouse.point, terminal).as_ref() == Some(&link)
                {
                    self.open(&link.address);
                }
            }
            HeldBy::Node(_) => self.click_the_nodes(mouse),
            HeldBy::Tab(grabbed) => self.drop_the_tab(grabbed),
        }
    }

    fn open(&mut self, address: &str) {
        let opening = if self.shows_this_computer() {
            opening_of(address, &self.name_of_this_computer)
        } else {
            opening_of_what_another_computer_shows(address, &self.name_of_this_computer)
        };
        match opening {
            Opening::InItsApp(address) => {
                let number = self.next_number_for_the_window();
                self.orders.push(Order::Open { number, address });
            }
            Opening::InTheFinder(path) => self.orders.push(Order::ShowInTheFinder(path)),
            Opening::Refused(why) => self
                .app
                .notices
                .tell_what_happened(why.to_owned(), self.now),
        }
    }

    pub(super) fn show_the_address_under_the_pointer(&mut self) {
        let is_a_button_held = !self.pointing.held.is_empty();
        let under = self.what_is_pointed_at();
        let looks_for_a_link = self.pointing.modifiers.hold(Modifier::Command)
            && self.app.takes_input()
            && !under
                .as_ref()
                .is_some_and(|under| under.reached.lies_over_the_window());
        if !looks_for_a_link {
            self.forget_the_runs_that_nothing_looks_at();
        }
        if is_a_button_held && looks_for_a_link {
            return;
        }
        let pointer = self.pointing.point;
        let link = under
            .filter(|_| looks_for_a_link)
            .and_then(|under| Some((under.point, under.reached.terminal()?)))
            .filter(|(point, under)| !self.misses_rows_at(*point, (under.terminal, Run::Address)))
            .and_then(|(_, under)| match under.does {
                DoesInATerminal::OpensALink(link) => Some((under.terminal, link)),
                DoesInATerminal::GoesToTheProgram
                | DoesInATerminal::Selects
                | DoesInATerminal::GivesItTheKeys => None,
            });
        self.app.address_under_the_pointer = link.as_ref().zip(pointer).map(|(found, pointer)| {
            let (_, link) = found;
            PointedAddress {
                address: link.address.clone(),
                pointer,
            }
        });
        self.pointing.link = link;
    }

    pub(super) fn take_the_wheel(&mut self, wheel: Wheel) {
        let Some(cell) = self.cell() else {
            return;
        };
        self.pointing.point = Some(wheel.point);
        let down = match wheel.unit {
            WheelUnit::Points => wheel.down,
            WheelUnit::Lines => wheel.down * cell.height,
        };
        if self.is_in_the_panel(wheel.point) {
            self.scroll_the_panel(-down);
            return;
        }
        let palette = (self.laid_out.layout).area_of_the_part(PartName::CommandPalette);
        if palette.is_some_and(|area| area.holds(wheel.point)) {
            let turned = (wheel.point, -down);
            self.laid_out
                .turn_the_part(PartName::CommandPalette, turned);
            return;
        }
        let Some((_, terminal)) = self.terminal_under(wheel.point) else {
            self.laid_out.turn(wheel.point, -down);
            return;
        };
        let back = self.pointing.rows_turned(terminal, (down, cell.height));
        if back != 0 {
            self.turn_the_rows(terminal, (back, wheel));
        }
    }

    fn turn_the_rows(&mut self, terminal: TerminalNumber, (back, wheel): (i64, Wheel)) {
        let may_tell_the_program = self.command_palette.is_none();
        if self.has_the_mouse(terminal, wheel.modifiers) {
            if !may_tell_the_program {
                return;
            }
            let Some(place) = self.cell_nearest_to(wheel.point, terminal) else {
                return;
            };
            let happened = if back > 0 {
                Happened::WheelUp
            } else {
                Happened::WheelDown
            };
            for _ in 0..back.unsigned_abs() {
                let event = MouseEvent {
                    happened,
                    modifiers: wheel.modifiers,
                    place,
                };
                self.report(terminal, event);
            }
            return;
        }
        let modes = self.forms_of(terminal).modes;
        let Some(known) = self.computer.terminal_mut(terminal) else {
            return;
        };
        if known.contents.is_the_main_screen() {
            known.contents.scroll_by(-back);
        } else if may_tell_the_program && modes.set.hold(Mode::WheelSendsCursorKeys) {
            let letter = if back > 0 { UP } else { DOWN };
            for _ in 0..back.unsigned_abs() {
                let bytes = bytes_of_a_cursor_key(letter, modes);
                self.send_input(terminal, (InputSource::Typed, bytes));
            }
        }
    }

    pub(super) fn press_an_element(&mut self, number: u32) {
        let is_of_the_shown_computer = self.app.told_elements_show(self.link.chosen());
        if number == NUMBER_OF_THE_BUTTON_FOR_A_NEW_TAB {
            if is_of_the_shown_computer {
                self.close_the_command_palette();
                self.press_the_button(number);
            }
            return;
        }
        let asked = self.asked_about();
        match self.app.told_act_of(number) {
            Some(ActOfAPress::Answers(about, is_confirmed))
                if is_of_the_shown_computer && asked == Some(about) =>
            {
                self.answer_the_question(is_confirmed);
            }
            Some(ActOfAPress::InThePanel(press)) if asked.is_none() && self.offers(press) => {
                self.press_for_the_others(press);
            }
            Some(ActOfAPress::Runs(command))
                if is_of_the_shown_computer
                    && asked.is_none()
                    && !self.elsewhere.has_an_open_panel() =>
            {
                self.press_what_runs(command);
            }
            Some(ActOfAPress::Answers(..) | ActOfAPress::InThePanel(_) | ActOfAPress::Runs(_))
            | None => {}
        }
    }

    fn press_what_runs(&mut self, command: Command) {
        if self.command_palette.is_some() {
            self.close_the_command_palette();
            self.run_as_a_key_does(command);
        } else {
            self.configuration.runtime.run(command);
        }
    }

    pub(super) fn choose(&mut self, item: MenuItem) {
        if self.is_the_quick_terminal() && item.acts_on_the_main_window() {
            self.tell_that_it_needs_the_main_window();
            return;
        }
        if let MenuItem::ForTabs(command) = item
            && !command.is_on(self.tabs_for_the_menu())
        {
            return;
        }
        if !item.acts_on_a_field() {
            self.close_the_command_palette();
        }
        let is_out_of_sight = !self.is_the_window_visible();
        if is_out_of_sight && item.puts_something_into_the_window() {
            self.orders.push(Order::Act(Act::ShowTheWindow));
        }
        let runtime = &mut self.configuration.runtime;
        let of_the_app = |command: &str| Command {
            command: command.to_owned(),
            arguments: Vec::new(),
        };
        match item {
            MenuItem::ForTabs(command) => self.run_as_a_key_does(of_the_app(command.name())),
            MenuItem::FindACommand => {
                self.run_as_a_key_does(of_the_app(OPENS_THE_COMMAND_PALETTE));
            }
            MenuItem::OpenTheSettings if is_out_of_sight => self.open_the_settings(),
            MenuItem::OpenTheSettings => self.open_or_close_the_settings(),
            MenuItem::OpenTheFileOfTheConfiguration => {
                runtime.run_for_the_menu_bar(of_the_app(OPENS_THE_FILE_OF_THE_CONFIGURATION));
            }
            MenuItem::AskAnAgentForTheSettings => {
                runtime.run_for_the_menu_bar(of_the_app(ASKS_AN_AGENT_FOR_THE_SETTINGS));
            }
            MenuItem::UseTheDefaultConfiguration => {
                let is_chosen = runtime.is_the_default_chosen();
                self.choose_the_default_in_both_windows(!is_chosen);
            }
            MenuItem::ChooseTheComputer => self.open_the_list_of_computers(),
            MenuItem::Quit => self.orders.push(Order::End),
            MenuItem::Copy => self.copy(),
            MenuItem::Paste => self.paste(),
            MenuItem::Find => self.open_the_find_bar(),
            MenuItem::ListTheEmoji => self.orders.push(Order::Act(Act::ListTheEmoji)),
            MenuItem::MakeTheTextLarger => self.app.fonts.make_the_text_larger(),
            MenuItem::MakeTheTextSmaller => self.app.fonts.make_the_text_smaller(),
            MenuItem::GoBackToTheDescribedSize => self.app.fonts.go_back_to_the_described_size(),
            MenuItem::MinimiseTheWindow => self.orders.push(Order::Act(Act::MinimiseTheWindow)),
            MenuItem::CloseTheWindow => self.orders.push(Order::Act(Act::CloseTheWindow)),
        }
    }

    fn text_selected_in_a_field(&self) -> Option<&str> {
        let of_the_name = self.field.as_ref().map(NameField::selected_text);
        let of_the_palette = || {
            self.command_palette
                .as_ref()
                .map(OpenPalette::selected_text)
        };
        let of_the_find_bar = || self.find_bar.as_ref().map(FindBar::selected_text);
        of_the_name.or_else(of_the_palette).or_else(of_the_find_bar)
    }

    pub(super) fn copy(&mut self) {
        self.pointing.drop_what_waits();
        if let Some(text) = self.text_selected_in_a_field().map(str::to_owned) {
            if !text.is_empty() {
                self.write_the_clipboard(text);
            }
        } else if !self.are_the_settings_open && !self.the_first_start_stands() {
            self.copy_the_selection();
        }
    }

    fn copy_the_selection(&mut self) {
        let Some(selected) = self.selection else {
            return;
        };
        self.copying = self
            .contents_of(selected.terminal)
            .and_then(|contents| Copying::of(selected.span, (selected.terminal, contents)));
        self.advance_the_copy();
    }

    pub(super) fn advance_the_copy(&mut self) {
        let Some(copying) = &mut self.copying else {
            return;
        };
        let terminal = copying.terminal;
        match copying.next_step() {
            Ok(CopyStep::Waits) => return,
            Ok(CopyStep::Reads(wanted)) if self.link.takes_input() => {
                let request = self.link.next_request();
                copying.note_that_it_asked(request);
                self.link.send(FromViewer::ReadHistory(read_of(
                    wanted,
                    (request, terminal),
                )));
                return;
            }
            Ok(CopyStep::Reads(_)) => self.tell_that_the_copy_failed(Failure::RowsMissing),
            Ok(CopyStep::Copied(text)) => {
                if !text.is_empty() {
                    self.write_the_clipboard(text);
                }
            }
            Err(failure) => self.tell_that_the_copy_failed(failure),
        }
        self.copying = None;
    }

    pub(super) fn tell_that_the_copy_failed(&mut self, failure: Failure) {
        self.app
            .notices
            .tell_what_happened(failure.sentence().to_owned(), self.now);
    }

    pub(super) fn read_the_history(&mut self) {
        if !self.link.takes_input() {
            return;
        }
        for (_, terminal, _) in self.terminals_in_the_window() {
            let Some(known) = self.computer.terminal_mut(terminal) else {
                continue;
            };
            if let Some(wanted) = known.contents.wanted_rows() {
                let request = self.link.next_request();
                known.contents.note_that_it_asked(request, wanted);
                self.pointing.note_that_rows_were_asked(terminal, self.now);
                self.link.send(FromViewer::ReadHistory(read_of(
                    wanted,
                    (request, terminal),
                )));
            }
        }
    }
}

pub(super) fn read_of(
    wanted: WantedRows,
    (request, terminal): (hanji_protocol::numbers::RequestNumber, TerminalNumber),
) -> ReadHistory {
    ReadHistory {
        request,
        terminal,
        numbering: wanted.numbering,
        first_row: wanted.first_row,
        count: wanted.count,
    }
}
