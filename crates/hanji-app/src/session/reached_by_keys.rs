use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::layout::Placed;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::steps::Step;

use crate::keys::table::{
    CODE_OF_SPACE, CODE_OF_TAB, CODE_OF_THE_DOWN_ARROW, CODE_OF_THE_LEFT_ARROW,
    CODE_OF_THE_RIGHT_ARROW, CODE_OF_THE_UP_ARROW,
};
use crate::session::Session;
use crate::session::typing::{has_no_modifier, is_a_plain_enter};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct ReachedPlace {
    part: PartName,
    number: usize,
    count_of_the_places: usize,
}

fn step_of(key: &Key) -> Option<Step> {
    if has_no_modifier(key) {
        return match key.code {
            CODE_OF_TAB => Some(Step::Next),
            CODE_OF_THE_DOWN_ARROW => Some(Step::Down),
            CODE_OF_THE_UP_ARROW => Some(Step::Up),
            CODE_OF_THE_RIGHT_ARROW => Some(Step::Right),
            CODE_OF_THE_LEFT_ARROW => Some(Step::Left),
            _ => None,
        };
    }
    let has_shift_alone = key.modifiers.hold(Modifier::Shift)
        && ![Modifier::Control, Modifier::Option, Modifier::Command]
            .into_iter()
            .any(|modifier| key.modifiers.hold(modifier));
    (key.code == CODE_OF_TAB && has_shift_alone).then_some(Step::Previous)
}

fn is_a_plain_space(key: &Key) -> bool {
    key.code == CODE_OF_SPACE && has_no_modifier(key)
}

impl Session {
    fn part_of_the_keys(&self) -> Option<PartName> {
        if self.the_first_start_stands() {
            Some(PartName::FirstStart)
        } else {
            self.are_the_settings_open.then_some(PartName::Settings)
        }
    }

    fn places_of_the_keys(&self, part: PartName) -> Vec<Placed> {
        self.laid_out
            .plan
            .as_ref()
            .map_or_default(|plan| plan.places_to_press(&self.laid_out.layout, part))
    }

    fn number_reached_among(&self, (part, places): (PartName, &[Placed])) -> Option<usize> {
        self.reached_by_the_keys
            .filter(|held| held.part == part && held.count_of_the_places == places.len())
            .map(|held| held.number)
    }

    pub(super) fn place_reached_by_the_keys(&self) -> Option<Placed> {
        let part = self.part_of_the_keys()?;
        let places = self.places_of_the_keys(part);
        let number = self.number_reached_among((part, &places))?;
        places.get(number).copied()
    }

    pub(super) fn forget_the_place_of_the_keys(&mut self) {
        self.reached_by_the_keys = None;
    }

    pub(super) fn takes_a_step_by(&mut self, key: &Key) -> bool {
        let Some(step) = step_of(key) else {
            return false;
        };
        let Some(part) = self.part_of_the_keys() else {
            return false;
        };
        let places = self.places_of_the_keys(part);
        let areas: Vec<Area> = places.iter().map(|placed| placed.area).collect();
        let reached = self.number_reached_among((part, &places));
        if let Some(number) = step.place_after(reached, &areas) {
            self.reached_by_the_keys = Some(ReachedPlace {
                part,
                number,
                count_of_the_places: places.len(),
            });
            if let Some(placed) = places.get(number) {
                self.laid_out.scroll_over_the_window_to(placed);
            }
        }
        true
    }

    pub(super) fn presses_the_reached_place_by(&mut self, key: &Key) -> bool {
        if !is_a_plain_space(key) && !is_a_plain_enter(key) {
            return false;
        }
        let Some(placed) = self.place_reached_by_the_keys() else {
            return false;
        };
        let plan = self.laid_out.plan.as_ref();
        let node = plan.and_then(|plan| plan.node(placed.node));
        let Some(order) = node.and_then(|node| node.on_click.clone()) else {
            return false;
        };
        self.laid_out.scroll_over_the_window_to(&placed);
        self.configuration.runtime.run(order);
        true
    }

    pub(super) fn line_around_the_reached_place(&self, color: Color) -> Option<Shape> {
        let is_covered = self.has_a_question()
            || self.elsewhere.has_an_open_panel()
            || self.command_palette.is_some();
        if is_covered {
            return None;
        }
        let placed = self.place_reached_by_the_keys()?;
        let plan = self.laid_out.plan.as_ref()?;
        plan.line_around(&self.laid_out.layout, (placed, color))
    }
}
