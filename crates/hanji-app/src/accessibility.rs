use std::time::{Duration, Instant};

use hanji_configuration::command::OpenQuestion;
use hanji_configuration::definitions::Order as Command;
use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::order::Order;

use crate::others::press::{Chosen, Press};

const REST_BETWEEN_TWO_ORDERS: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AskedAbout {
    DroppedInput,
    Paste(u32),
    Closing(OpenQuestion),
}

#[derive(Clone, PartialEq, Debug)]
pub enum ActOfAPress {
    Runs(Command),
    InThePanel(Press),
    Answers(AskedAbout, bool),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct ActsOfPresses {
    pub computer: Option<Chosen>,
    pub of_the_numbers: Vec<(u32, ActOfAPress)>,
    pub of_the_menus: Vec<(u32, Command)>,
}

#[derive(Debug, Default)]
pub struct ToldElements {
    elements: Vec<Element>,
    acts: ActsOfPresses,
    told_at: Option<Instant>,
    is_a_change_waiting: bool,
}

impl ToldElements {
    pub fn order_for(
        &mut self,
        (elements, acts): (Vec<Element>, &ActsOfPresses),
        now: Instant,
    ) -> Option<Order> {
        self.is_a_change_waiting = false;
        if elements == self.elements && *acts == self.acts {
            return None;
        }
        if self.end_of_the_rest().is_some_and(|end| now < end) {
            self.is_a_change_waiting = true;
            return None;
        }
        self.told_at = Some(now);
        self.elements.clone_from(&elements);
        self.acts.clone_from(acts);
        Some(Order::ShowElements(elements))
    }

    #[must_use]
    pub fn act_of(&self, number: u32) -> Option<ActOfAPress> {
        let mut acts = self.acts.of_the_numbers.iter();
        let (_, act) = acts.find(|(told, _)| *told == number)?;
        Some(act.clone())
    }

    #[must_use]
    pub fn menu_of(&self, number: u32) -> Option<Command> {
        let mut commands = self.acts.of_the_menus.iter();
        let (_, command) = commands.find(|(told, _)| *told == number)?;
        Some(command.clone())
    }

    #[must_use]
    pub fn show(&self, computer: Chosen) -> bool {
        self.acts.computer == Some(computer)
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.end_of_the_rest().filter(|_| self.is_a_change_waiting)
    }

    fn end_of_the_rest(&self) -> Option<Instant> {
        self.told_at.map(|at| at + REST_BETWEEN_TWO_ORDERS)
    }
}
