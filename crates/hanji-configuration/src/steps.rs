use crate::pipe::shape::Area;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Next,
    Previous,
    Down,
    Up,
    Right,
    Left,
}

fn middle_across(area: Area) -> f32 {
    area.x + area.width / 2.0
}

fn middle_down(area: Area) -> f32 {
    area.y + area.height / 2.0
}

fn reaches_the_middle_of(area: Area, other: Area) -> bool {
    let middle = middle_down(other);
    area.y <= middle && middle < area.y + area.height
}

fn stand_in_one_row(one: Area, other: Area) -> bool {
    reaches_the_middle_of(one, other) || reaches_the_middle_of(other, one)
}

fn nearest(from: Area, others: &[(usize, Area)]) -> Option<usize> {
    let down = |area: Area| (middle_down(area) - middle_down(from)).abs();
    let across = |area: Area| (middle_across(area) - middle_across(from)).abs();
    let (_, in_the_row) = others
        .iter()
        .min_by(|(_, one), (_, other)| down(*one).total_cmp(&down(*other)))?;
    others
        .iter()
        .filter(|(_, area)| stand_in_one_row(*area, *in_the_row))
        .min_by(|(_, one), (_, other)| across(*one).total_cmp(&across(*other)))
        .map(|(number, _)| *number)
}

impl Step {
    fn leads(self, from: Area, to: Area) -> bool {
        let is_in_the_row = stand_in_one_row(from, to);
        match self {
            Self::Next | Self::Previous => false,
            Self::Down => !is_in_the_row && middle_down(from) < middle_down(to),
            Self::Up => !is_in_the_row && middle_down(to) < middle_down(from),
            Self::Right => is_in_the_row && middle_across(from) < middle_across(to),
            Self::Left => is_in_the_row && middle_across(to) < middle_across(from),
        }
    }

    #[must_use]
    pub fn place_after(self, reached: Option<usize>, places: &[Area]) -> Option<usize> {
        let last = places.len().checked_sub(1)?;
        let Some(reached) = reached.filter(|number| *number <= last) else {
            return Some(if self == Self::Previous { last } else { 0 });
        };
        match self {
            Self::Next => Some(if reached == last { 0 } else { reached + 1 }),
            Self::Previous => Some(reached.checked_sub(1).unwrap_or(last)),
            Self::Down | Self::Up | Self::Right | Self::Left => {
                let from = *places.get(reached)?;
                let others: Vec<(usize, Area)> = places
                    .iter()
                    .copied()
                    .enumerate()
                    .filter(|(_, area)| self.leads(from, *area))
                    .collect();
                nearest(from, &others).or(Some(reached))
            }
        }
    }
}
