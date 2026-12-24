use hanji_protocol::drawer_rows::rows_beside_an_open_drawer;

use crate::configuration::layout::{Axis, NodePlace, Plan, gaps_between};
use crate::configuration::tree::{Length, PlaceName};
use crate::drawing::numbers::whole_part_of;
use crate::pipe::shape::Size;

const FEWEST_COLUMNS: f32 = 20.0;
const FEWEST_ROWS_OF_A_TAB: f32 = 5.0;
const FEWEST_ROWS_OF_A_TERMINAL: u16 = 5;
const ROWS_FROM_WHICH_THE_FEWEST_HOLD: u16 = 10;
const PART_OF_A_ROW_LOST_BY_ROUNDING: f32 = 0.001;

#[derive(Clone, PartialEq, Debug)]
pub struct SizedChildren {
    pub sizes: Vec<(NodePlace, f32)>,
    pub gap: f32,
}

fn rows_in(height: f32, cell: Size) -> u16 {
    whole_part_of(height / cell.height + PART_OF_A_ROW_LOST_BY_ROUNDING)
}

fn rows_of_the_drawer((described, height): (Option<Length>, f32), cell: Size) -> u16 {
    let rows = rows_in(height, cell);
    let wanted = match described {
        None => return rows_beside_an_open_drawer(rows).of_the_drawer,
        Some(Length::Points(points)) => rows_in(points, cell),
        Some(Length::Percent(percent)) => {
            whole_part_of(f32::from(rows) * percent / 100.0 + PART_OF_A_ROW_LOST_BY_ROUNDING)
        }
    };
    if rows < ROWS_FROM_WHICH_THE_FEWEST_HOLD {
        return rows / 2;
    }
    wanted.clamp(FEWEST_ROWS_OF_A_TERMINAL, rows - FEWEST_ROWS_OF_A_TERMINAL)
}

impl Plan {
    fn is_the_place(&self, place: NodePlace, name: PlaceName) -> bool {
        self.node(place)
            .is_some_and(|node| node.place() == Some(name))
    }

    fn holds_a_terminal(&self, place: NodePlace) -> bool {
        let mut left = vec![place];
        while let Some(place) = left.pop() {
            if self.is_the_place(place, PlaceName::AgentTerminal)
                || self.is_the_place(place, PlaceName::Drawer)
            {
                return true;
            }
            left.extend(self.children(place));
        }
        false
    }

    pub(super) fn is_too_small_for_the_terminals(
        &self,
        (place, extent): (NodePlace, f32),
        (axis, cell): (Axis, Size),
    ) -> bool {
        extent < axis.fewest(cell) && self.holds_a_terminal(place)
    }

    pub(super) fn keep_the_terminals(
        &self,
        children: &mut SizedChildren,
        (axis, along, cell): (Axis, f32, Size),
    ) {
        let is_of_the_terminals: Vec<bool> = children
            .sizes
            .iter()
            .map(|(child, _)| self.holds_a_terminal(*child))
            .collect();
        if !is_of_the_terminals.contains(&true) {
            return;
        }
        let sum_where = |of_the_terminals: bool, sizes: &[(NodePlace, f32)]| -> f32 {
            sizes
                .iter()
                .zip(&is_of_the_terminals)
                .filter(|(_, held)| **held == of_the_terminals)
                .map(|((_, size), _)| size)
                .sum()
        };
        let others = sum_where(false, &children.sizes);
        let gaps = gaps_between(children.sizes.len(), children.gap);
        let least = axis.fewest(cell).min(along);
        if sum_where(true, &children.sizes) < least && others > 0.0 {
            let part = ((along - gaps - least) / others).clamp(0.0, 1.0);
            let rest = along - gaps - others * part;
            let mut rest = Some(rest.max(0.0));
            for ((_, size), of_the_terminals) in children.sizes.iter_mut().zip(&is_of_the_terminals)
            {
                *size = if *of_the_terminals {
                    rest.take().unwrap_or_default()
                } else {
                    *size * part
                };
            }
        }
        if axis == Axis::Down {
            self.give_the_drawer_whole_rows(children, cell);
        }
    }

    fn give_the_drawer_whole_rows(&self, children: &mut SizedChildren, cell: Size) {
        let place_of = |name: PlaceName| {
            children
                .sizes
                .iter()
                .position(|(child, _)| self.is_the_place(*child, name))
        };
        let (Some(agent), Some(drawer)) = (
            place_of(PlaceName::AgentTerminal),
            place_of(PlaceName::Drawer),
        ) else {
            return;
        };
        let size_at = |place: usize| children.sizes.get(place).map_or(0.0, |(_, size)| *size);
        let height = size_at(agent) + size_at(drawer);
        let described = children
            .sizes
            .get(drawer)
            .and_then(|(child, _)| self.node(*child)?.style.height);
        let rows = rows_of_the_drawer((described, height), cell);
        let of_the_drawer = f32::from(rows) * cell.height;
        for (place, size) in [(agent, height - of_the_drawer), (drawer, of_the_drawer)] {
            if let Some((_, held)) = children.sizes.get_mut(place) {
                *held = size;
            }
        }
    }
}

impl Axis {
    fn fewest(self, cell: Size) -> f32 {
        match self {
            Self::Across => FEWEST_COLUMNS * cell.width,
            Self::Down => FEWEST_ROWS_OF_A_TAB * cell.height,
        }
    }
}
