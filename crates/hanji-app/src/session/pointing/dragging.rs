use std::time::{Duration, Instant};

use hanji_configuration::dragging::{Grabbed, Mark, Turn, Way, place_from_1_beside};
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::{Button, Mouse};
use hanji_configuration::shapes::LooksPointedAt;
use hanji_protocol::numbers::TabNumber;
use hanji_protocol::tabs::{Tab, TabChange};

use crate::session::pointing::reaching::PointedAt;
use crate::session::pointing::{HeldBy, Pointing};
use crate::session::{Asked, Session};

const TIME_BETWEEN_TWO_ROWS_OF_A_LIST: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct ListInMotion {
    way: Way,
    pub(super) goes_on_at: Instant,
}

impl Pointing {
    pub(in crate::session) fn dragged(&self) -> Option<Grabbed> {
        match self.held_by(Button::Left) {
            Some(HeldBy::Tab(grabbed)) => Some(*grabbed),
            Some(
                HeldBy::App
                | HeldBy::TryAgain
                | HeldBy::Button(_)
                | HeldBy::Panel(_)
                | HeldBy::Program(_)
                | HeldBy::Selecting(_)
                | HeldBy::Link(..)
                | HeldBy::Node(_),
            )
            | None => None,
        }
    }
}

impl Session {
    pub(super) fn grabbed_by(&self, mouse: Mouse) -> Option<Grabbed> {
        let plan = self.laid_out.plan.as_ref()?;
        plan.grabbed_at(&self.laid_out.layout, mouse.point)
            .filter(|_| mouse.is_of_the_left_button_without_control())
    }

    pub(super) fn begin_to_drag_a_tab(&mut self, grabbed: Grabbed, mouse: Mouse) {
        let node = self
            .laid_out
            .plan
            .as_ref()
            .and_then(|plan| plan.node_of_the(grabbed, &self.laid_out.layout));
        let has_left_the_node = node.is_some_and(|node| !node.is_seen_at(mouse.point));
        if has_left_the_node && !self.has_a_question() {
            self.pointing.clicks.give_way_to_a_drag();
            self.pointing.hold(mouse.button, HeldBy::Tab(grabbed));
        }
    }

    pub(in crate::session) fn end_the_drag_of_a_tab(&mut self) {
        if self.pointing.dragged().is_some() {
            self.pointing.hold(Button::Left, HeldBy::App);
        }
        self.pointing.list_in_motion = None;
    }

    fn mark_of_the(&self, grabbed: Grabbed) -> Option<(Mark, u32)> {
        let plan = self.laid_out.plan.as_ref()?;
        let point = self.pointing.point?;
        let mark = plan.mark_of_the(grabbed, (&self.laid_out.layout, point))?;
        let tabs: Vec<TabNumber> = self
            .computer
            .tabs()
            .iter()
            .map(|tab: &Tab| tab.number)
            .collect();
        let place = place_from_1_beside(&tabs, (grabbed.tab, mark.beside))?;
        Some((mark, place))
    }

    pub(super) fn drop_the_tab(&mut self, grabbed: Grabbed) {
        self.pointing.list_in_motion = None;
        if let Some((_, place_from_1)) = self.mark_of_the(grabbed) {
            let tab = grabbed.tab;
            self.ask_for_a_change(TabChange::Move { tab, place_from_1 }, Asked::ForAPlace);
        }
    }

    pub(in crate::session) fn what_looks_pointed_at(
        &self,
        pointed: Option<&PointedAt>,
    ) -> LooksPointedAt {
        let Some(grabbed) = self.pointing.dragged() else {
            return pointed.map_or(LooksPointedAt::Nothing, |pointed| {
                self.how_the_nodes_look(pointed)
            });
        };
        self.laid_out
            .plan
            .as_ref()
            .and_then(|plan| plan.node_of_the(grabbed, &self.laid_out.layout))
            .map_or(LooksPointedAt::Nothing, |placed| {
                LooksPointedAt::Alone(placed.node)
            })
    }

    pub(in crate::session) fn line_of_the_drag(&self, color: Color) -> Option<Shape> {
        let (mark, _) = self.mark_of_the(self.pointing.dragged()?)?;
        Some(Shape::Fill {
            area: mark.line,
            radius: 0.0,
            color,
        })
    }

    fn turn_of_the_list(&self) -> Option<Turn> {
        let grabbed = self.pointing.dragged()?;
        let point = self.pointing.point?;
        let plan = self.laid_out.plan.as_ref()?;
        plan.turn_for_the(grabbed, (&self.laid_out.layout, point))
    }

    pub(in crate::session) fn move_the_list_under_a_drag(&mut self) {
        while let (Some(turn), Some(point)) = (self.turn_of_the_list(), self.pointing.point) {
            let goes_on_at = self
                .pointing
                .list_in_motion
                .filter(|moving| moving.way == turn.way)
                .map_or(self.now + TIME_BETWEEN_TWO_ROWS_OF_A_LIST, |moving| {
                    moving.goes_on_at
                });
            let is_due = goes_on_at <= self.now;
            self.pointing.list_in_motion = Some(ListInMotion {
                way: turn.way,
                goes_on_at: if is_due {
                    goes_on_at + TIME_BETWEEN_TWO_ROWS_OF_A_LIST
                } else {
                    goes_on_at
                },
            });
            if !is_due {
                return;
            }
            self.laid_out.turn(point, turn.points);
            self.lay_out();
        }
        self.pointing.list_in_motion = None;
    }
}
