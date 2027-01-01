use hanji_configuration::layout::NodePlace;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::order::{Order, ShapeOfTheMouse};
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, Mouse, MousePhase};
use hanji_configuration::shapes::LooksPointedAt;
use hanji_configuration::view::TerminalOfATab;
use hanji_protocol::numbers::TerminalNumber;

use crate::app::ReachedInTheApp;
use crate::contents::text::Link;
use crate::own_look::Touch;
use crate::session::Session;
use crate::session::pointing::{HeldBy, Pointing};

#[derive(Clone, PartialEq, Eq, Debug)]
pub(in crate::session) enum DoesInATerminal {
    OpensALink(Link),
    GoesToTheProgram,
    Selects,
    GivesItTheKeys,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(in crate::session) struct ReachedTerminal {
    pub(super) which: TerminalOfATab,
    pub(super) terminal: TerminalNumber,
    pub(super) does: DoesInATerminal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::session) enum PlaceInThePalette {
    Command,
    Field,
    Nothing,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(in crate::session) enum Reached {
    InTheApp(ReachedInTheApp),
    Question(Option<u32>),
    Panel(Option<u32>),
    FieldOfThePanel,
    InThePalette(PlaceInThePalette),
    BesideThePalette,
    NameField,
    ButtonOfAText(u32),
    Terminal(ReachedTerminal),
    Node,
    FindField,
    Nothing,
}

#[derive(Clone, PartialEq, Debug)]
pub(in crate::session) struct PointedAt {
    pub(super) point: Point,
    pub(super) reached: Reached,
    touch: Touch,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct ShapeOfAPress {
    held: Vec<Button>,
    shape: ShapeOfTheMouse,
}

impl DoesInATerminal {
    const fn shape(&self) -> ShapeOfTheMouse {
        match self {
            Self::OpensALink(_) => ShapeOfTheMouse::Hand,
            Self::GoesToTheProgram | Self::GivesItTheKeys => ShapeOfTheMouse::Arrow,
            Self::Selects => ShapeOfTheMouse::Text,
        }
    }
}

impl Reached {
    const fn shape(&self) -> ShapeOfTheMouse {
        match self {
            Self::InTheApp(ReachedInTheApp::Notice | ReachedInTheApp::TryAgain)
            | Self::Question(Some(_))
            | Self::Panel(Some(_))
            | Self::InThePalette(PlaceInThePalette::Command)
            | Self::ButtonOfAText(_)
            | Self::Node => ShapeOfTheMouse::Hand,
            Self::FieldOfThePanel
            | Self::InThePalette(PlaceInThePalette::Field)
            | Self::NameField
            | Self::FindField => ShapeOfTheMouse::Text,
            Self::Terminal(under) => under.does.shape(),
            Self::InTheApp(ReachedInTheApp::WhyItHasNoHolder)
            | Self::Question(None)
            | Self::Panel(None)
            | Self::InThePalette(PlaceInThePalette::Nothing)
            | Self::BesideThePalette
            | Self::Nothing => ShapeOfTheMouse::Arrow,
        }
    }

    pub(super) const fn lies_over_the_window(&self) -> bool {
        match self {
            Self::InTheApp(ReachedInTheApp::Notice)
            | Self::Question(_)
            | Self::Panel(_)
            | Self::FieldOfThePanel
            | Self::InThePalette(_)
            | Self::BesideThePalette => true,
            Self::InTheApp(ReachedInTheApp::TryAgain | ReachedInTheApp::WhyItHasNoHolder)
            | Self::NameField
            | Self::ButtonOfAText(_)
            | Self::Terminal(_)
            | Self::Node
            | Self::FindField
            | Self::Nothing => false,
        }
    }

    pub(super) const fn number(&self) -> Option<u32> {
        match self {
            Self::Question(number) | Self::Panel(number) => *number,
            Self::ButtonOfAText(number) => Some(*number),
            Self::InTheApp(_)
            | Self::FieldOfThePanel
            | Self::InThePalette(_)
            | Self::BesideThePalette
            | Self::NameField
            | Self::Terminal(_)
            | Self::Node
            | Self::FindField
            | Self::Nothing => None,
        }
    }

    pub(super) fn terminal(self) -> Option<ReachedTerminal> {
        match self {
            Self::Terminal(under) => Some(under),
            Self::InTheApp(_)
            | Self::Question(_)
            | Self::Panel(_)
            | Self::FieldOfThePanel
            | Self::InThePalette(_)
            | Self::BesideThePalette
            | Self::NameField
            | Self::ButtonOfAText(_)
            | Self::Node
            | Self::FindField
            | Self::Nothing => None,
        }
    }
}

impl PointedAt {
    pub(in crate::session) fn touched_number(&self) -> Option<(u32, Touch)> {
        Some((self.reached.number()?, self.touch))
    }

    pub(in crate::session) const fn touched_in_the_app(&self) -> Option<(ReachedInTheApp, Touch)> {
        match self.reached {
            Reached::InTheApp(reached) => Some((reached, self.touch)),
            Reached::Question(_)
            | Reached::Panel(_)
            | Reached::FieldOfThePanel
            | Reached::InThePalette(_)
            | Reached::BesideThePalette
            | Reached::NameField
            | Reached::ButtonOfAText(_)
            | Reached::Terminal(_)
            | Reached::Node
            | Reached::FindField
            | Reached::Nothing => None,
        }
    }

    pub(in crate::session) fn is_in_the_palette(&self) -> bool {
        matches!(self.reached, Reached::InThePalette(_))
    }
}

impl Pointing {
    pub(in crate::session) fn goes_on_with_what_closed_the_palette(&self, mouse: Mouse) -> bool {
        self.closed_the_palette && mouse.clicks > 1
    }

    fn let_the_shape_go(&mut self, button: Button) {
        if let Some(press) = &mut self.shape_of_a_press {
            press.held.retain(|other| *other != button);
        }
        self.shape_of_a_press.take_if(|press| press.held.is_empty());
    }

    fn hold_the_shape(&mut self, button: Button, shape: ShapeOfTheMouse) {
        self.let_the_shape_go(button);
        let held = Vec::new();
        self.shape_of_a_press
            .get_or_insert(ShapeOfAPress { held, shape })
            .held
            .push(button);
    }
}

impl Session {
    pub(in crate::session) fn is_over_why_it_has_no_holder(&self, point: Point) -> bool {
        let is_for_the_palette = || {
            let in_the_app = self.app.reached_by_a_press_at(point, self.now);
            self.command_palette.is_some() && in_the_app != Some(ReachedInTheApp::Notice)
        };
        self.app.shows_why_it_has_no_holder()
            && (self.is_in_the_panel(point) || is_for_the_palette())
    }

    pub(in crate::session) fn reached_by_a_press_at(
        &self,
        (point, modifiers): (Point, Modifiers),
    ) -> Reached {
        let in_the_app = if self.is_over_why_it_has_no_holder(point) {
            None
        } else {
            self.app.reached_by_a_press_at(point, self.now)
        };
        in_the_app.map_or_else(
            || self.reached_below_the_app_at((point, modifiers)),
            Reached::InTheApp,
        )
    }

    pub(super) fn reached_below_the_app_at(
        &self,
        (point, modifiers): (Point, Modifiers),
    ) -> Reached {
        if self.has_a_question() {
            let question = self.placed_question();
            return Reached::Question(question.and_then(|block| block.button_at(point)));
        }
        if self.elsewhere.has_an_open_panel() {
            let panel = self.placed_panel();
            if panel
                .as_ref()
                .is_some_and(|panel| panel.has_a_field_at(point))
            {
                return Reached::FieldOfThePanel;
            }
            return Reached::Panel(panel.and_then(|panel| panel.number_at(point)));
        }
        if self.command_palette.is_some() {
            return self.reached_with_the_palette_at(point);
        }
        let name = self
            .field
            .as_ref()
            .and_then(|field| self.laid_out.text_of_the_field(field.tab));
        if name.is_some_and(|placed| placed.is_seen_at(point)) {
            return Reached::NameField;
        }
        let blocks = self.placed_blocks_of_the_terminals();
        if let Some(number) = blocks.iter().find_map(|block| block.button_at(point)) {
            return Reached::ButtonOfAText(number);
        }
        if let Some((which, terminal)) = self.terminal_under(point) {
            let does = if blocks.iter().any(|block| block.covers(point)) {
                DoesInATerminal::GivesItTheKeys
            } else {
                self.what_a_press_does_in(terminal, (point, modifiers))
            };
            return Reached::Terminal(ReachedTerminal {
                which,
                terminal,
                does,
            });
        }
        self.reached_among_the_nodes_at(point)
    }

    fn reached_with_the_palette_at(&self, point: Point) -> Reached {
        let layout = &self.laid_out.layout;
        let palette = layout.area_of_the_part(PartName::CommandPalette);
        if !palette.is_some_and(|area| area.holds(point)) {
            return Reached::BesideThePalette;
        }
        let place = (PartName::CommandPalette, point);
        let plan = self.laid_out.plan.as_ref();
        let field = self.laid_out.find_field();
        Reached::InThePalette(
            if plan.is_some_and(|plan| plan.order_at(layout, place).is_some()) {
                PlaceInThePalette::Command
            } else if field.is_some_and(|placed| placed.is_seen_at(point)) {
                PlaceInThePalette::Field
            } else {
                PlaceInThePalette::Nothing
            },
        )
    }

    fn what_a_press_does_in(
        &self,
        terminal: TerminalNumber,
        (point, modifiers): (Point, Modifiers),
    ) -> DoesInATerminal {
        let link = modifiers
            .hold(Modifier::Command)
            .then(|| self.link_under(point, terminal))
            .flatten();
        if let Some(link) = link {
            DoesInATerminal::OpensALink(link)
        } else if self.has_the_mouse(terminal, modifiers) {
            DoesInATerminal::GoesToTheProgram
        } else {
            DoesInATerminal::Selects
        }
    }

    fn reached_among_the_nodes_at(&self, point: Point) -> Reached {
        let clicked = self
            .laid_out
            .plan
            .as_ref()
            .and_then(|plan| plan.takes_the_click_at(&self.laid_out.layout, point));
        if clicked.is_some() {
            return Reached::Node;
        }
        let find_field = self.laid_out.find_field();
        if find_field.is_some_and(|placed| placed.is_seen_at(point)) {
            Reached::FindField
        } else {
            Reached::Nothing
        }
    }

    pub(in crate::session) fn what_is_pointed_at(&self) -> Option<PointedAt> {
        let point = self.pointing.point.filter(|_| self.app.takes_input())?;
        let reached = self.reached_by_a_press_at((point, self.pointing.modifiers));
        let touch = if self.is_pressed(point, &reached) {
            Touch::Pressed
        } else {
            Touch::UnderThePointer
        };
        Some(PointedAt {
            point,
            reached,
            touch,
        })
    }

    fn is_pressed(&self, point: Point, reached: &Reached) -> bool {
        match self.pointing.held_by(Button::Left) {
            Some(HeldBy::TryAgain) => *reached == Reached::InTheApp(ReachedInTheApp::TryAgain),
            Some(HeldBy::Button(number) | HeldBy::Panel(number)) => {
                reached.number() == Some(*number)
            }
            Some(HeldBy::Node(_)) => {
                let is_on_a_node = match reached {
                    Reached::Node | Reached::InThePalette(PlaceInThePalette::Command) => true,
                    Reached::InTheApp(_)
                    | Reached::Question(_)
                    | Reached::Panel(_)
                    | Reached::FieldOfThePanel
                    | Reached::InThePalette(
                        PlaceInThePalette::Field | PlaceInThePalette::Nothing,
                    )
                    | Reached::BesideThePalette
                    | Reached::NameField
                    | Reached::ButtonOfAText(_)
                    | Reached::Terminal(_)
                    | Reached::FindField
                    | Reached::Nothing => false,
                };
                is_on_a_node && self.pressed_node_at(point).is_some()
            }
            Some(
                HeldBy::App
                | HeldBy::Program(_)
                | HeldBy::Selecting(_)
                | HeldBy::Link(..)
                | HeldBy::Tab(_),
            )
            | None => false,
        }
    }

    fn pressed_node_at(&self, point: Point) -> Option<NodePlace> {
        let plan = self.laid_out.plan.as_ref()?;
        self.pointing
            .clicks
            .node_that_a_release_clicks(point, (plan, &self.laid_out.layout))
            .filter(|_| !self.pointing.modifiers.hold(Modifier::Control))
    }

    pub(super) fn how_the_nodes_look(&self, pointed: &PointedAt) -> LooksPointedAt {
        if pointed.reached.lies_over_the_window() && !pointed.is_in_the_palette() {
            return LooksPointedAt::Nothing;
        }
        let point = pointed.point;
        (pointed.touch == Touch::Pressed)
            .then(|| self.pressed_node_at(point))
            .flatten()
            .map_or(LooksPointedAt::WhatIsAt(point), |node| {
                LooksPointedAt::WhatIsAtWithAPressOn(point, node)
            })
    }

    pub(in crate::session) fn keep_the_shape_of_a_press(&mut self, mouse: Mouse) {
        match mouse.phase {
            MousePhase::Press | MousePhase::PressThatActivates => {
                let shape = if self.app.takes_input() {
                    let reached = self.reached_by_a_press_at((mouse.point, mouse.modifiers));
                    reached.shape()
                } else {
                    ShapeOfTheMouse::Arrow
                };
                self.pointing.hold_the_shape(mouse.button, shape);
            }
            MousePhase::Release => self.pointing.let_the_shape_go(mouse.button),
            MousePhase::Motion => self.pointing.shape_of_a_press = None,
            MousePhase::Drag => {}
        }
    }

    fn shape_of_the_mouse(&self) -> ShapeOfTheMouse {
        if !self.app.takes_input() {
            return ShapeOfTheMouse::Arrow;
        }
        if let Some(press) = &self.pointing.shape_of_a_press {
            return press.shape;
        }
        self.what_is_pointed_at()
            .map_or(ShapeOfTheMouse::Arrow, |pointed| pointed.reached.shape())
    }

    pub(in crate::session) fn show_the_shape_of_the_mouse(&mut self) {
        let shape = self.shape_of_the_mouse();
        if self.pointing.shown_shape != shape {
            self.pointing.shown_shape = shape;
            self.orders.push(Order::ShowTheMouseAs(shape));
        }
    }
}
